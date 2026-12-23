//! Inbound Calls (see GLOSSARY.md): a voice agent's ended phone calls, posted to a signed webhook
//! and saved raw before anything processes them.

use ring::hmac;

use crate::features::{
    activities::{ActivityInput, log_activity},
    chat,
    companies::{Filters, INTERACTION_TYPES, iso_date, today},
    contacts::{ContactInput, save_contact},
    db::{WorkspaceId, in_workspace, pool},
    llm, public_url,
};

/// The shared secret and the Workspace Calls go into, from `INTAKE_SECRET` and
/// `INTAKE_WORKSPACE_ID`; None while either is unset or the id isn't a number, which turns the
/// webhook off.
// shortcut: one secret and one Workspace for the whole app; give each Workspace its own secret
// when a second customer connects a voice agent.
pub fn config() -> Option<(String, WorkspaceId)> {
    let secret = std::env::var("INTAKE_SECRET")
        .ok()
        .filter(|s| !s.is_empty())?;
    let workspace = std::env::var("INTAKE_WORKSPACE_ID").ok()?.parse().ok()?;
    Some((secret, WorkspaceId(workspace)))
}

/// Whether `signature` is `sha256=<hex>` of the HMAC-SHA256 of `body` keyed by `secret`, compared
/// in constant time.
// shortcut: no timestamp in the signature, so a captured request can be sent again and is stored
// twice; sign a timestamp too once Calls come from outside the demo.
pub fn verify(secret: &str, body: &[u8], signature: &str) -> bool {
    let Some(tag) = signature
        .strip_prefix("sha256=")
        .and_then(|h| hex::decode(h).ok())
    else {
        return false;
    };
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    hmac::verify(&key, body, &tag).is_ok()
}

/// What `receive` refuses.
#[derive(Debug, PartialEq, Eq)]
pub struct NotJson;

/// Saves `body` as a `received` Inbound Call in `workspace`; its id. A body Postgres won't take
/// as JSON is refused and nothing is stored.
pub async fn receive(workspace: WorkspaceId, body: &[u8]) -> sqlx::Result<Result<i64, NotJson>> {
    let Ok(text) = std::str::from_utf8(body) else {
        return Ok(Err(NotJson));
    };
    let saved = sqlx::query_scalar(
        "insert into inbound_calls (workspace_id, payload) values ($1, $2::jsonb) returning id",
    )
    .bind(workspace.0)
    .bind(text)
    .fetch_one(pool())
    .await;
    match saved {
        Ok(id) => Ok(Ok(id)),
        // Class 22, data exception: not JSON, or JSON Postgres can't store (a \u0000).
        Err(sqlx::Error::Database(e)) if e.code().is_some_and(|c| c.starts_with("22")) => {
            Ok(Err(NotJson))
        }
        Err(e) => Err(e),
    }
}

/// What the LLM must answer: the shape [`SYSTEM`] asks for.
#[derive(serde::Deserialize)]
struct Reading {
    /// The id of one of the Workspace's Companies, or null when the Call names none of them.
    company: Option<String>,
    /// One of [`INTERACTION_TYPES`].
    topic: String,
    contact: Option<ContactReading>,
    summary: String,
    #[serde(default)]
    next_step: String,
}

#[derive(serde::Deserialize)]
struct ContactReading {
    name: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    email: String,
    #[serde(default)]
    phone: String,
}

const SYSTEM: &str = "You read the transcript of a sales phone call for a CRM. Answer with one \
JSON object and nothing else: {\"company\": the id of the Company the caller is from, chosen from \
the list given, or null if it is none of them; \"topic\": what the call was about, exactly one of \
the topics given; \"contact\": {\"name\", \"title\", \"email\", \"phone\"} for the caller, using \
\"\" for anything not said, or null if they gave no name; \"summary\": one or two sentences; \
\"next_step\": the agreed next step, or \"\"}. Never invent a Company, email or phone number.";

/// Processes a `received` Inbound Call: the LLM reads its transcript, and a Call Activity (and
/// the caller as a Contact, when new) is logged on the Company it names. The Call becomes
/// `processed`, or `failed` with a reason and nothing written. Any other Call is left alone.
pub async fn process(id: i64) -> sqlx::Result<()> {
    let call: Option<(i64, String, String)> = sqlx::query_as(
        "select workspace_id, coalesce(payload->>'transcript', ''), coalesce(payload->>'caller', '')
         from inbound_calls where id = $1 and status = 'received'",
    )
    .bind(id)
    .fetch_optional(pool())
    .await?;
    let Some((workspace, transcript, caller)) = call else {
        return Ok(());
    };
    let workspace = WorkspaceId(workspace);
    let outcome = match read(workspace, &transcript).await? {
        Ok((reading, company)) => {
            let line = chat_line(&company, &caller, &reading);
            let written = write(workspace, id, &caller, reading).await?;
            if written.is_ok()
                && let Err(e) = chat::post(line).await
            {
                println!("Inbound Call {id} processed but not posted: {e}");
            }
            written
        }
        Err(reason) => Err(reason),
    };
    if let Err(reason) = outcome {
        sqlx::query(
            "update inbound_calls set status = 'failed', error = $2 where id = $1 and status = 'received'",
        )
        .bind(id)
        .bind(reason)
        .execute(pool())
        .await?;
    }
    Ok(())
}

/// What a processed Call posts to chat: the Company, who called, the next step and a link.
fn chat_line(company: &str, caller: &str, reading: &Reading) -> String {
    // One line, and well inside Discord's 2,000 characters whatever the LLM wrote.
    let short = |s: &str| -> String {
        let line = s.split_whitespace().collect::<Vec<_>>().join(" ");
        line.chars().take(300).collect()
    };
    let contact = reading.contact.as_ref().map_or(caller, |c| &c.name);
    let mut line = format!("Inbound Call from {}", short(company));
    for (label, value) in [("Contact", contact), ("Next step", &reading.next_step)] {
        let value = short(value);
        if !value.is_empty() {
            line += &format!(" · {label}: {value}");
        }
    }
    let path = Filters::default().href_with_company(reading.company.as_deref().unwrap_or_default());
    format!("{line} · {}{path}", public_url().trim_end_matches('/'))
}

/// Asks the LLM about `transcript` and checks its answer; the answer and its Company's name.
/// `Err` is the reason the Call fails.
async fn read(
    workspace: WorkspaceId,
    transcript: &str,
) -> sqlx::Result<Result<(Reading, String), String>> {
    if transcript.trim().is_empty() {
        return Ok(Err("The Call has no transcript.".to_owned()));
    }
    // shortcut: every Company goes in the prompt; search first when a Workspace has thousands.
    let companies: Vec<(String, String)> = in_workspace(
        "select id, name from companies where workspace_id = $1 order by name",
        workspace,
    )
    .fetch_all(pool())
    .await?;
    let list: Vec<String> = companies
        .iter()
        .map(|(id, name)| format!("{id}: {name}"))
        .collect();
    let user = format!(
        "Companies (id: name):\n{}\n\nTopics: {}\n\nTranscript:\n{transcript}",
        list.join("\n"),
        INTERACTION_TYPES.join(", "),
    );
    let reply = match llm::complete(SYSTEM.to_owned(), user).await {
        Ok(reply) => reply,
        Err(reason) => return Ok(Err(reason)),
    };
    // Some models wrap JSON in a Markdown fence even when asked not to.
    let json = reply
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```");
    let reading: Reading = match serde_json::from_str(json) {
        Ok(r) => r,
        Err(e) => {
            return Ok(Err(format!(
                "The LLM's answer wasn't the JSON asked for: {e}."
            )));
        }
    };
    let Some(id) = &reading.company else {
        return Ok(Err(
            "The Call names none of this Workspace's Companies.".to_owned()
        ));
    };
    let Some((_, name)) = companies.iter().find(|(c, _)| c == id) else {
        return Ok(Err(format!(
            "The LLM named a Company this Workspace doesn't have: {id}."
        )));
    };
    if !INTERACTION_TYPES.contains(&reading.topic.as_str()) {
        return Ok(Err(format!(
            "The LLM chose an unknown topic: {}.",
            reading.topic
        )));
    }
    if reading.summary.trim().is_empty() {
        return Ok(Err("The LLM gave no summary.".to_owned()));
    }
    let name = name.clone();
    Ok(Ok((reading, name)))
}

/// Logs the Call Activity, adds the Contact when the Company has no one by that name, and marks
/// the Call `processed`, all in one transaction; `Err` writes nothing, not even the Activity.
async fn write(
    workspace: WorkspaceId,
    id: i64,
    caller: &str,
    reading: Reading,
) -> sqlx::Result<Result<(), String>> {
    let company = reading.company.unwrap_or_default();
    let mut tx = pool().begin().await?;
    let input = ActivityInput {
        company: company.clone(),
        kind: "Call".to_owned(),
        label: reading.topic,
        // shortcut: dated the app's compiled-in TODAY, as every page counts from it; use the
        // Call's own date once the app runs on the real calendar.
        date: iso_date(today()),
    };
    match log_activity(&mut *tx, workspace, input).await? {
        Ok(true) => {}
        Ok(false) => {
            return Ok(Err(
                "The Company was deleted before the Call was logged.".to_owned()
            ));
        }
        Err(e) => return Ok(Err(format!("The Activity was refused: {e}"))),
    }
    if let Some(contact) = reading.contact {
        let exists: bool = sqlx::query_scalar(
            "select exists (select from contacts where workspace_id = $1 and company_id = $2
                 and lower(name) = lower(trim($3)))",
        )
        .bind(workspace.0)
        .bind(&company)
        .bind(&contact.name)
        .fetch_one(&mut *tx)
        .await?;
        if !exists {
            let phone = if contact.phone.is_empty() {
                caller.to_owned()
            } else {
                contact.phone
            };
            let input = ContactInput {
                company: company.clone(),
                name: contact.name,
                title: contact.title,
                email: contact.email,
                phone,
            };
            if let Err(e) = save_contact(&mut *tx, workspace, None, input).await? {
                return Ok(Err(format!(
                    "The caller couldn't be added as a Contact: {e}"
                )));
            }
        }
    }
    sqlx::query(
        "update inbound_calls set status = 'processed', summary = $2, next_step = $3, error = null
         where id = $1",
    )
    .bind(id)
    .bind(reading.summary.trim())
    .bind(reading.next_step.trim())
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Ok(()))
}

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct InboundCall {
    /// `YYYY-MM-DD HH:MM UTC`.
    pub received: String,
    /// The payload's `caller`, or empty without one.
    pub caller: String,
    pub status: String,
    /// The summary of a `processed` Call, or why it `failed`.
    pub detail: String,
}

/// A Workspace's Inbound Calls, newest first.
// shortcut: every Call on one page; paginate when a Workspace has hundreds.
pub async fn inbound_calls(workspace: WorkspaceId) -> sqlx::Result<Vec<InboundCall>> {
    in_workspace(
        "select to_char(received_at at time zone 'UTC', 'YYYY-MM-DD HH24:MI') || ' UTC' as received,
            coalesce(payload->>'caller', '') as caller, status,
            coalesce(error, summary, '') as detail
         from inbound_calls where workspace_id = $1 order by received_at desc, id desc",
        workspace,
    )
    .fetch_all(pool())
    .await
}

/// The header a caller sends for `body`.
#[cfg(test)]
pub fn sign(secret: &str, body: &[u8]) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    format!("sha256={}", hex::encode(hmac::sign(&key, body)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ana's Workspace with one Company, Acme Rockets (`acme`), and a `received` Call.
    async fn a_call(transcript: &str) -> (WorkspaceId, i64) {
        // The second Call finds Ana already signed up.
        let _ = crate::features::users::sign_up("Ana", "ana@example.com", "correct horse").await;
        let workspace: i64 = sqlx::query_scalar(
            "select m.workspace_id from memberships m join users u on u.id = m.user_id
             where u.email = 'ana@example.com'",
        )
        .fetch_one(pool())
        .await
        .unwrap();
        let workspace = WorkspaceId(workspace);
        sqlx::query(
            "insert into companies (workspace_id, id, name, owner, win_probability,
                 interaction_date, interaction_type, tags)
             values ($1, 'acme', 'Acme Rockets', 'Ana', 50, '2026-01-01', 'Call', '{Enterprise}')
             on conflict do nothing",
        )
        .bind(workspace.0)
        .execute(pool())
        .await
        .unwrap();
        let body = format!(r#"{{"caller":"+63 917 555 0100","transcript":{transcript:?}}}"#);
        let id = receive(workspace, body.as_bytes()).await.unwrap().unwrap();
        (workspace, id)
    }

    fn reply(json: &str) {
        llm::REPLIES.lock().unwrap().push(Ok(json.to_owned()));
    }

    /// (status, summary, next step, error) of the Call.
    async fn outcome(id: i64) -> (String, Option<String>, Option<String>, Option<String>) {
        sqlx::query_as("select status, summary, next_step, error from inbound_calls where id = $1")
            .bind(id)
            .fetch_one(pool())
            .await
            .unwrap()
    }

    async fn written() -> (i64, i64) {
        sqlx::query_as(
            "select (select count(*) from activities a join workspaces w on w.id = a.workspace_id
                     where not w.demo),
                    (select count(*) from contacts c join workspaces w on w.id = c.workspace_id
                     where not w.demo)",
        )
        .fetch_one(pool())
        .await
        .unwrap()
    }

    const GOOD: &str = r#"{"company":"acme","topic":"Pricing","contact":{"name":"Mia Santos","title":"Head of Ops","email":"mia@acme.test","phone":""},"summary":"Mia asked for Enterprise pricing.","next_step":"Send a quote by Friday"}"#;

    #[sqlx::test]
    async fn a_transcript_becomes_a_call_activity_and_a_new_contact(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let (workspace, id) = a_call("Hi, it's Mia from Acme Rockets, about pricing.").await;
        reply(&format!("```json\n{GOOD}\n```"));
        process(id).await.unwrap();
        assert_eq!(
            outcome(id).await,
            (
                "processed".to_owned(),
                Some("Mia asked for Enterprise pricing.".to_owned()),
                Some("Send a quote by Friday".to_owned()),
                None
            )
        );
        let acts = crate::features::activities::activities(workspace)
            .await
            .unwrap();
        assert_eq!(acts.len(), 1);
        assert_eq!(
            (
                acts[0].company.id.as_str(),
                acts[0].kind.label(),
                acts[0].label
            ),
            ("acme", "Call", "Pricing")
        );
        let contacts = crate::features::contacts::contacts(workspace)
            .await
            .unwrap();
        assert_eq!(contacts.len(), 1);
        assert_eq!(
            (contacts[0].name.as_str(), contacts[0].phone.as_str()),
            ("Mia Santos", "+63 917 555 0100")
        );

        // Processing again changes nothing; a second Call from Mia adds no second Contact.
        process(id).await.unwrap();
        let (_, again) = a_call("Mia again.").await;
        reply(&GOOD.replace("Mia Santos", "mia santos"));
        process(again).await.unwrap();
        assert_eq!(outcome(again).await.0, "processed");
        assert_eq!(written().await, (2, 1));
    }

    #[sqlx::test]
    async fn a_bad_answer_or_no_answer_fails_the_call_and_writes_nothing(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let bad_email = GOOD.replace("mia@acme.test", "not-an-email");
        let unknown = GOOD.replace(r#""acme""#, r#""globex""#);
        let none = GOOD.replace(r#""acme""#, "null");
        let topic = GOOD.replace("Pricing", "Gossip");
        let cases: [(Result<&str, &str>, &str); 7] = [
            (Ok("Sure! Here is the JSON."), "wasn't the JSON asked for"),
            (Ok(r#"{"company":"acme"}"#), "wasn't the JSON asked for"),
            (Ok(&unknown), "doesn't have: globex"),
            (Ok(&none), "names none of this Workspace's Companies"),
            (Ok(&topic), "unknown topic: Gossip"),
            (
                Err("The LLM didn't answer within 30 seconds."),
                "within 30 seconds",
            ),
            // The Activity is valid; the Contact isn't, so the Activity is rolled back too.
            (
                Ok(&bad_email),
                "couldn't be added as a Contact: Enter a valid email address.",
            ),
        ];
        for (answer, reason) in cases {
            let (_, id) = a_call("Hi, it's Mia from Acme Rockets.").await;
            llm::REPLIES
                .lock()
                .unwrap()
                .push(answer.map(str::to_owned).map_err(str::to_owned));
            process(id).await.unwrap();
            let (status, summary, _, error) = outcome(id).await;
            assert_eq!(status, "failed", "{reason}");
            assert!(summary.is_none());
            assert!(
                error.as_deref().unwrap_or_default().contains(reason),
                "{error:?}"
            );
            assert_eq!(written().await, (0, 0), "{reason}");
        }

        // No transcript: failed without asking the LLM.
        let (_, id) = a_call("  ").await;
        process(id).await.unwrap();
        assert_eq!(
            outcome(id).await.3.as_deref(),
            Some("The Call has no transcript.")
        );
        assert!(llm::REPLIES.lock().unwrap().is_empty());
    }

    /// Points `CHAT_WEBHOOK_URL` at `url`.
    fn chat_to(url: &str) {
        // SAFETY: nextest runs each test in its own process, and nothing else reads the
        // environment while this is set.
        unsafe {
            std::env::set_var("CHAT_WEBHOOK_URL", url);
            std::env::set_var("PUBLIC_URL", "https://crms.test/");
        }
    }

    #[sqlx::test]
    async fn a_processed_call_posts_once_to_chat_and_a_failed_post_leaves_it_processed(
        db: sqlx::PgPool,
    ) {
        crate::features::db::init(db).await.unwrap();
        let (url, seen) = chat::local_webhook("200 OK");
        chat_to(&url);
        // A failed Call posts nothing: the one post the server takes is the next Call's.
        let (_, failed) = a_call("Hi.").await;
        process(failed).await.unwrap();
        let (_, id) = a_call("Hi, it's Mia from Acme Rockets.").await;
        reply(GOOD);
        process(id).await.unwrap();
        assert_eq!(
            seen.join().unwrap(),
            serde_json::json!({ "text": "Inbound Call from Acme Rockets · Contact: Mia Santos · \
                Next step: Send a quote by Friday · https://crms.test/?company=acme" })
        );
        let (url, seen) = chat::local_webhook("404 Not Found");
        chat_to(&url);
        let (_, id) = a_call("Mia again.").await;
        reply(GOOD);
        process(id).await.unwrap();
        seen.join().unwrap();
        assert_eq!(outcome(id).await.0, "processed");
        chat_to("");
        assert_eq!(chat::post("unset".to_owned()).await, Ok(()));
    }

    #[test]
    fn a_chat_line_is_one_line_without_empty_parts() {
        let mut reading: Reading = serde_json::from_str(GOOD).unwrap();
        reading.contact = None;
        reading.next_step = "Call\nback".to_owned();
        assert!(
            chat_line("Acme", "+63 917", &reading)
                .starts_with("Inbound Call from Acme · Contact: +63 917 · Next step: Call back · ")
        );
        reading.next_step = String::new();
        assert!(chat_line("Acme", "", &reading).starts_with("Inbound Call from Acme · http"));
    }

    #[test]
    fn only_the_secrets_signature_of_this_exact_body_verifies() {
        let body = br#"{"caller":"+63 917 555 0100"}"#;
        let good = sign("s3cret", body);
        assert!(verify("s3cret", body, &good));
        assert!(!verify("other", body, &good));
        assert!(!verify(
            "s3cret",
            br#"{"caller":"+63 917 555 0199"}"#,
            &good
        ));
        assert!(!verify("s3cret", body, good.trim_start_matches("sha256=")));
        assert!(!verify("s3cret", body, "sha256=zz"));
        assert!(!verify("s3cret", body, ""));
    }
}
