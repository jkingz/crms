//! `/mcp`: the CRM as MCP tools, so Claude Desktop or another AI assistant can search Companies and
//! log Activities. The same `features/` functions the pages and `/api/v1` call.

use std::{fmt::Display, sync::Arc};

use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{Implementation, ServerCapabilities, ServerConfig},
    schemars, tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
    },
};
use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{
        Body, Method,
        request::{self, Request},
        response::IntoResponse,
        route,
    },
};

use crate::{
    app::api::{CompanyRow, bearer_user, company_detail},
    features::{
        activities::{ActivityInput, Kind, activities, log_activity},
        companies::{INTERACTION_TYPES, TODAY, companies, company_by_id},
        db::pool,
        users::User,
    },
};

/// One MCP message, from a client that sends an `/api/v1` bearer token; anyone else gets 401.
// shortcut: a Member's own API token instead of a Connected App's (ADR 0008), so it can write and
// no Admin can revoke it alone; replace it with ADR 0007's OAuth in M23.
#[route(POST "/mcp")]
async fn mcp(cx: &Cx, body: Body) -> Result<impl IntoResponse> {
    let user = bearer_user(cx).await?;
    let mut req = Request::new(body);
    *req.method_mut() = Method::POST;
    *req.headers_mut() = request::headers(cx).clone();
    // Stateless with plain JSON answers: on Vercel the next request may reach another instance. The
    // Host check guards local servers with no sign-in; here every request needs the token.
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .disable_allowed_hosts();
    let service = StreamableHttpService::new(
        move || Ok(Crm { user: user.clone() }),
        Arc::new(NeverSessionManager::default()),
        config,
    );
    Ok(service.handle(req).await)
}

/// The tools, bound to the token's User: no tool takes a Workspace, so none can name another's.
struct Crm {
    user: User,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct Search {
    /// Part of the Company's name, in any case. Leave out to list every Company.
    name: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct CompanyId {
    /// The Company's id, from search_companies.
    id: String,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct ActivityList {
    /// Only this Company's Activities: its id, from search_companies.
    company: Option<String>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct NewActivity {
    /// The Company's id, from search_companies.
    company: String,
    #[serde(rename = "type")]
    #[schemars(extend("enum" = Kind::ALL.map(Kind::label)))]
    kind: String,
    /// What it was about.
    #[schemars(extend("enum" = INTERACTION_TYPES))]
    about: String,
    /// YYYY-MM-DD, up to CRMS's today. Leave out for CRMS's today.
    date: Option<String>,
}

#[derive(Serialize)]
struct ActivityRow {
    company_id: String,
    company: String,
    #[serde(rename = "type")]
    kind: &'static str,
    about: &'static str,
    owner: String,
    date: String,
}

/// The most Activities one call lists.
const MAX_ACTIVITIES: usize = 50;

/// A tool's answer: JSON, or an error the assistant reads.
type Answer = std::result::Result<String, String>;

#[tool_router]
impl Crm {
    #[tool(
        description = "Find Companies by name. Returns each one's id, Owner, Tags, Open Deals, Pipeline Value in US dollars, Win Probability and Last Interaction.",
        annotations(read_only_hint = true)
    )]
    async fn search_companies(&self, Parameters(q): Parameters<Search>) -> Answer {
        let name = q.name.unwrap_or_default().trim().to_lowercase();
        let rows = companies(self.user.workspace).await.map_err(failed)?;
        json(
            &rows
                .into_iter()
                .filter(|c| c.name.to_lowercase().contains(&name))
                .map(CompanyRow::from)
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        description = "Get one Company with its Owner's contact details, Pipeline Health and Activity counts.",
        annotations(read_only_hint = true)
    )]
    async fn get_company(&self, Parameters(q): Parameters<CompanyId>) -> Answer {
        let company = company_by_id(self.user.workspace, &q.id)
            .await
            .map_err(failed)?
            .ok_or(NO_COMPANY)?;
        json(
            &company_detail(self.user.workspace, company)
                .await
                .map_err(failed)?,
        )
    }

    #[tool(
        description = "List the 50 newest Activities (Calls, Emails, Meetings and Notes), newest first, for one Company or all of them.",
        annotations(read_only_hint = true)
    )]
    async fn list_activities(&self, Parameters(q): Parameters<ActivityList>) -> Answer {
        if let Some(id) = &q.company {
            company_by_id(self.user.workspace, id)
                .await
                .map_err(failed)?
                .ok_or(NO_COMPANY)?;
        }
        let rows = activities(self.user.workspace).await.map_err(failed)?;
        json(
            &rows
                .into_iter()
                .filter(|a| q.company.as_ref().is_none_or(|id| a.company.id == *id))
                .take(MAX_ACTIVITIES)
                .map(|a| ActivityRow {
                    kind: a.kind.label(),
                    about: a.label,
                    owner: a.owner().to_owned(),
                    date: a.date(),
                    company_id: a.company.id,
                    company: a.company.name,
                })
                .collect::<Vec<_>>(),
        )
    }

    #[tool(
        description = "Log a Call, Email, Meeting or Note with a Company. Every Member of the Workspace sees it.",
        annotations(read_only_hint = false, destructive_hint = false)
    )]
    async fn log_activity(&self, Parameters(a): Parameters<NewActivity>) -> Answer {
        // The Demo User is read-only: the Demo Workspace is shared by every visitor.
        if self.user.is_demo() {
            return Err("The demo is read-only.".to_owned());
        }
        // shortcut: dated CRMS's compiled-in TODAY by default, as every page counts from it; use
        // the real date once the app runs on the real calendar.
        let date = a.date.unwrap_or_else(|| TODAY.to_owned());
        let logged = format!("Logged the {} on {date}.", a.kind);
        let input = ActivityInput {
            company: a.company,
            kind: a.kind,
            label: a.about,
            date,
        };
        let found = log_activity(pool(), self.user.workspace, input)
            .await
            .map_err(failed)?
            .map_err(|e| format!("{e} CRMS's today is {TODAY}."))?;
        if found {
            Ok(logged)
        } else {
            Err(NO_COMPANY.to_owned())
        }
    }
}

#[tool_handler]
impl ServerHandler for Crm {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("crms", env!("CARGO_PKG_VERSION")))
            .with_instructions(format!(
                "CRMS is a sales CRM. Tools take a Company's id: find it with search_companies \
                 first. CRMS's calendar is fixed, and its today is {TODAY}: count days from it, and \
                 log nothing later."
            ))
    }
}

const NO_COMPANY: &str = "No Company has that id. Find it with search_companies.";

/// Logs what went wrong and tells the assistant only that something did.
fn failed(e: impl Display) -> String {
    println!("MCP tool failed: {e}");
    "CRMS couldn't do that. Try again.".to_owned()
}

fn json(value: &impl Serialize) -> Answer {
    serde_json::to_string(value).map_err(failed)
}
