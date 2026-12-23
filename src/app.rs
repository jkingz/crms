mod activities;
mod api;
mod auth;
mod button;
mod command_palette;
mod companies;
mod contacts;
mod deals;
mod demo;
mod detail;
mod forecast;
mod gate;
mod header;
mod healthz;
mod intake;
mod legal;
mod mcp;
mod members;
mod new_company;
mod notifications;
mod password_reset;
mod profile;
mod rate_limit;
mod robots;
mod security_headers;
mod sheet;
mod sidebar;
mod sign_in;
mod sign_out;
mod sign_up;
mod theme;
mod toolbar;
mod verify_email;
mod welcome;

use crate::features::companies::{
    Filters, MAX_COMPANIES, NewCompany, Owner, add_company, companies, companies_csv,
    delete_company, filter_companies, keep_selected, owners, profile_by_name, selected_ids,
    update_company, uploaded_logo,
};
use topcoat::{
    Result,
    asset::{AssetBundle, AssetConfig, RouterBuilderAssetExt, asset},
    context::{BaseUrl, Cx},
    cookie::CookieLayer,
    font::{Font, font},
    metadata::{Metadata, Robots},
    router::{
        BodyLimit, ForwardedHeader, Router, RouterBuilderDiscoverExt, Slot, TrustedProxies,
        content::multipart::Multipart,
        error::{SeeOther, bad_request, forbidden, not_found, see_other},
        layout, module_router, page, path_param, query_params,
        response::IntoResponse,
        route,
    },
    runtime::RuntimeLayer,
    tailwind,
    view::{View, ViewExt, view},
};

/// The body font, a variable Geist (latin subset), served from `fonts/`.
const GEIST: Font = font! {
    "Geist",
    @font-face {
        src: url(asset!("../fonts/Geist-latin.woff2")) format("woff2");
        font-weight: 100 900;
        font-display: swap;
    }
};

/// The display face (Medium only).
const INTER_DISPLAY: Font = font! {
    "InterDisplay",
    @font-face {
        src: url(asset!("../fonts/InterDisplay-Medium.woff2")) format("woff2");
        font-weight: 500;
        font-display: swap;
    }
};

/// Builds the application's router, with the asset bundle beside the executable.
pub fn router() -> std::io::Result<Router> {
    Ok(routes(AssetBundle::load()?.into()))
}

/// The router with `assets` for its asset URLs; tests pass ones that need no bundle on disk.
#[expect(
    clippy::expect_used,
    reason = "a malformed PUBLIC_URL is a deploy mistake; failing at startup surfaces it"
)]
fn routes(assets: AssetConfig) -> Router {
    // The pages and layouts of this module and its submodules, with paths derived
    // from the module tree.
    module_router!()
        .discover()
        .assets(assets)
        .with(
            BaseUrl::new(crate::features::public_url())
                .expect("PUBLIC_URL is an absolute http(s) URL"),
        )
        .trusted_proxies(trusted_proxies())
        .layer(security_headers::layer())
        .layer(CookieLayer::new())
        // Lets the browser runtime rerun pages; register it after other layers.
        .layer(RuntimeLayer::new())
        .build()
}

/// Where the client's IP address comes from, for rate limits. Locally it is the connection;
/// behind the host's proxy, the header `CLIENT_IP_HEADER` names (README §Configuration).
#[expect(
    clippy::expect_used,
    reason = "a malformed CLIENT_IP_HEADER is a deploy mistake; failing at startup surfaces it"
)]
fn trusted_proxies() -> TrustedProxies {
    match std::env::var("CLIENT_IP_HEADER") {
        Ok(name) => TrustedProxies::new()
            .nearest(1)
            .header(ForwardedHeader::Single(
                name.parse().expect("CLIENT_IP_HEADER is a header name"),
            )),
        Err(_) => TrustedProxies::new(),
    }
}

/// Every page is kept out of search results unless it says otherwise (only the landing page).
#[layout(with(Metadata::new().title("CRMS").robots(Robots::new().index(false).follow(false))))]
async fn root(cx: &Cx, slot: Slot<'_>) -> Result<impl View> {
    Ok(view! {
        <!DOCTYPE html>
        <html lang="en" class=(format!("{} {}", theme::html_class(cx), sidebar::html_class(cx)).trim().to_owned())>
            <head>
                topcoat::metadata::tags()
                <link rel="icon" type="image/svg+xml" href=(asset!("../assets/favicon.svg"))>
                <link rel="stylesheet" href=(tailwind::stylesheet!())>
                topcoat::font::link(font: GEIST)
                topcoat::font::link(font: INTER_DISPLAY)
                <script src=(asset!("../assets/button.js"))></script>
                <script src=(asset!("../assets/shell.js"))></script>
                <script src=(asset!("../assets/new-company.js"))></script>
                topcoat::runtime::script()
                topcoat::dev::script()
            </head>
            // Esc closes an open sheet through its close link, so it navigates like a click; with a
            // modal dialog open over it, Esc closes only the dialog.
            <body
                class="relative z-0 font-sans antialiased"
                onkeydown="if (event.key === 'Escape' && !document.querySelector('dialog:modal')) document.querySelector('[role=dialog]:not([inert]) [data-close]')?.click()"
            >
                (slot)
            </body>
        </html>
    })
}

/// The table's sort and filters (ADR 0001). Raw strings: [`Filters::parse`] validates them.
#[query_params(error = bad_request)]
struct HomeQuery {
    sort: Option<String>,
    owner: Option<String>,
    segment: Option<String>,
    stage: Option<String>,
    window: Option<String>,
    team: Option<String>,
    /// Only the page reads these: the open Company Detail or Owner profile.
    company: Option<String>,
    profile: Option<String>,
}

/// The query's sort and filters; an Owner filter names one of `owners`.
fn filters(cx: &Cx, owners: &[Owner]) -> Result<Filters> {
    let q = query_params::<HomeQuery>(cx)?;
    Ok(Filters::parse(
        q.sort.as_deref(),
        q.owner.as_deref(),
        q.stage.as_deref(),
        q.window.as_deref(),
        q.team.as_deref(),
        q.segment.as_deref(),
        owners,
    ))
}

#[page(with(Metadata::new().title("Companies · CRMS")))]
async fn home(cx: &Cx) -> Result<impl View> {
    let user = gate::signed_in(cx).await?;
    let owners = owners(user.workspace).await?;
    let filters = filters(cx, &owners)?;
    // An unknown id opens nothing, like an unknown filter value.
    let q = query_params::<HomeQuery>(cx)?;
    let all = companies(user.workspace).await?;
    let first = all.is_empty();
    let full = all.len() >= MAX_COMPANIES;
    let company = q
        .company
        .as_deref()
        .and_then(|id| all.iter().find(|c| c.id == id).cloned());
    // One sheet at a time: the app's links never carry both, and a hand-made URL shows the Company.
    // shortcut: the Current User's profile is `?profile=<their name>`, so a User named like a demo
    // Owner can't open that Owner's profile; give the Current User its own key if Owners become real.
    let profile = q
        .profile
        .as_deref()
        .filter(|_| company.is_none())
        .and_then(|name| {
            if name == user.name {
                Some(profile::Person::CurrentUser(user.clone()))
            } else {
                profile_by_name(&owners, name).map(profile::Person::Owner)
            }
        });
    let rows = filter_companies(all, &filters, &owners);
    let count = rows.len();
    let workspace = user.workspace;
    let demo = user.is_demo();
    // Boxed to keep the stack small: debug builds overflow the 2 MB test threads without it.
    Ok(view! {
        <main inert=(company.is_some() || profile.is_some()) class="flex h-dvh max-w-full overflow-hidden">
            sidebar::sidebar(filters: filters.clone(), current: "Companies", workspace: workspace, demo: demo)
            <section id="companies" class="flex min-h-0 min-w-0 flex-1 flex-col">
                header::companies_header(
                    profile: filters.href_with_profile(&user.name),
                    user: user.clone(),
                    filters: filters.clone(),
                    title: "Companies",
                    tab: 0,
                )
                toolbar::toolbar(filters: filters.clone(), count: count, demo: demo, owners: owners.clone())
                if !demo {
                    new_company::new_company(filters: filters.clone(), owners: owners.clone(), full: full)
                }
                companies::companies_table(
                    rows: rows,
                    filters: filters.clone(),
                    open: company.as_ref().map(|c| c.id.clone()),
                    owners: owners.clone(),
                    first: first,
                )
            </section>
        </main>
        // Outside `main`, so an open sheet making `main` inert leaves the palette usable.
        command_palette::command_palette(filters: filters.clone(), demo: demo, workspace: workspace)
        detail::company_detail(company: company, filters: filters.clone(), close: filters.href(), workspace: workspace, demo: demo)
        profile::owner_profile(person: profile, filters: filters, workspace: workspace)
    }
    .boxed())
}

/// Adds a Company from the New Company form, then shows the table with the same filters.
/// The form already checks the name and logo; this refuses what slips past it with a 400.
#[route(POST "/companies", with(BodyLimit::max(3 * 1024 * 1024)))]
async fn create_company(cx: &Cx, form: Multipart) -> Result<SeeOther> {
    // The Demo User is read-only: the Demo Workspace is shared by every visitor.
    let user = gate::signed_in(cx).await?;
    if user.is_demo() {
        return Err(forbidden().into());
    }
    add_company(user.workspace, company_form(form).await?)
        .await?
        .map_err(bad_request)?;
    Ok(see_other(
        filters(cx, &owners(user.workspace).await?)?.href(),
    ))
}

/// The New Company and edit forms' fields.
async fn company_form(mut form: Multipart) -> Result<NewCompany> {
    let mut input = NewCompany::default();
    while let Some(field) = form.next_field().await? {
        let name = field.name().unwrap_or_default().to_owned();
        if name == "logo" {
            let content_type = field.content_type().unwrap_or_default().to_owned();
            let bytes = field.bytes().await?;
            // No file chosen still sends an empty part.
            if !bytes.is_empty() {
                input.logo = Some((content_type, bytes.to_vec()));
            }
            continue;
        }
        let value = field.text().await?;
        match name.as_str() {
            "name" => input.name = value,
            "segment" => input.segment = value,
            "stage" => input.stage = value,
            "owner" => input.owner = value,
            "pipeline" => input.pipeline_value = value,
            "deals" => input.open_deals = value,
            "win" => input.win_probability = value,
            "date" => input.interaction_date = value,
            "type" => input.interaction_type = value,
            "remove_logo" => input.remove_logo = true,
            _ => {}
        }
    }
    Ok(input)
}

/// The page an edit or delete was made from; [`auth::safe_next`] checks it.
#[query_params(error = bad_request)]
struct NextQuery {
    next: Option<String>,
}

path_param!(id);

/// Saves the Company Detail's edit form.
#[route(POST "/companies/{id}", with(BodyLimit::max(3 * 1024 * 1024)))]
async fn edit_company(cx: &Cx, form: Multipart) -> Result<SeeOther> {
    let user = gate::signed_in(cx).await?;
    if user.is_demo() {
        return Err(forbidden().into());
    }
    let next = query_params::<NextQuery>(cx)?.next.as_deref();
    let found = update_company(user.workspace, id(cx), company_form(form).await?)
        .await?
        .map_err(bad_request)?;
    if !found {
        return Err(not_found().into());
    }
    Ok(see_other(auth::safe_next(next)))
}

/// Deletes a Company, confirmed on the Company Detail.
#[route(POST "/companies/{id}/delete")]
async fn remove_company(cx: &Cx) -> Result<SeeOther> {
    let user = gate::signed_in(cx).await?;
    if user.is_demo() {
        return Err(forbidden().into());
    }
    if !delete_company(user.workspace, id(cx)).await? {
        return Err(not_found().into());
    }
    let next = query_params::<NextQuery>(cx)?.next.as_deref();
    Ok(see_other(auth::safe_next(next)))
}

/// An uploaded logo of the Current User's Workspace. Sandboxed so an SVG opened on its own
/// can't run script on this origin.
#[route(GET "/logos/{id}")]
async fn logo(cx: &Cx) -> Result<impl IntoResponse> {
    let user = gate::signed_in(cx).await?;
    let Some((content_type, bytes)) = uploaded_logo(user.workspace, id(cx)).await? else {
        return Err(not_found().into());
    };
    Ok((
        [
            ("content-type", content_type),
            ("x-content-type-options", "nosniff"),
            (
                "content-security-policy",
                "default-src 'none'; style-src 'unsafe-inline'; sandbox",
            ),
        ],
        bytes,
    ))
}

/// The rows the table shows for the same query string, as a CSV download; with `id=` values,
/// only those rows (Export selected).
#[route(GET "/companies.csv")]
async fn export_csv(cx: &Cx) -> Result<impl IntoResponse> {
    let user = gate::signed_in(cx).await?;
    let owners = owners(user.workspace).await?;
    let query = topcoat::router::request::uri(cx).query().unwrap_or("");
    let rows = filter_companies(
        companies(user.workspace).await?,
        &filters(cx, &owners)?,
        &owners,
    );
    let rows = keep_selected(rows, &selected_ids(query));
    let csv = companies_csv(&rows);
    Ok((
        [
            ("content-type", "text/csv; charset=utf-8"),
            (
                "content-disposition",
                "attachment; filename=\"companies.csv\"",
            ),
        ],
        csv,
    ))
}

#[cfg(test)]
mod tests {
    use topcoat::{
        asset::{AssetConfig, MANIFEST_VERSION, Manifest, ManifestEntry, RawAsset},
        router::{Body, StatusCode, header},
    };

    use super::routes;

    /// Every `asset!` in this test binary, listed under its source path: enough to render
    /// pages without bundling files first.
    fn assets() -> AssetConfig {
        let exe = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let assets = RawAsset::find_in_binary(&exe)
            .into_iter()
            .map(|a| ManifestEntry {
                id: a.id(),
                file: a.path().to_owned(),
                hash: String::new(),
                content_type: String::new(),
            })
            .collect();
        AssetConfig::hosted_at(
            "/assets",
            Manifest {
                version: MANIFEST_VERSION,
                assets,
            },
        )
    }

    fn request(method: &str, path: &str) -> topcoat::router::request::Request {
        http::Request::builder()
            .method(method)
            .uri(path)
            .header(header::HOST, "localhost")
            .header(header::ORIGIN, "http://localhost")
            .body(Body::empty())
            .unwrap()
    }

    #[sqlx::test]
    async fn pages_have_their_own_titles_and_only_the_landing_page_is_indexed(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let body = |res: topcoat::router::response::Response| async {
            let b = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&b).into_owned()
        };
        let landing = body(app.handle(request("GET", "/welcome")).await).await;
        assert!(landing.contains("<title>CRMS: a quiet sales CRM for small B2B teams</title>"));
        assert!(landing.contains(r#"<meta name="description""#));
        assert!(landing.contains(r#"<meta property="og:image" content="http"#));
        assert!(landing.contains(r#"<meta property="og:image:width" content="1200""#));
        assert!(landing.contains(r#"<meta name="twitter:card" content="summary_large_image""#));
        assert!(!landing.contains("noindex"));
        // The pictured board has Deals to move, and every phrase of the Call has its field.
        assert_eq!(landing.matches(r#"data-mover="1""#).count(), 3);
        for field in ["company", "contact", "email", "about", "next"] {
            for part in ["take", "field"] {
                let part = format!(r#"data-{part}="{field}""#);
                assert_eq!(landing.matches(&part).count(), 1, "{part}");
            }
        }
        // GSAP and Lenis load on the landing page and nowhere else (ADR 0004).
        assert!(landing.contains("gsap") && landing.contains("lenis"));

        let session = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );
        let mut titles = std::collections::HashSet::new();
        for path in ["/", "/deals", "/forecast", "/contacts", "/activities"] {
            let html = body(app.handle(with(request("GET", path), &session)).await).await;
            assert!(html.contains("noindex"), "{path}");
            assert!(!html.contains("gsap") && !html.contains("lenis"), "{path}");
            let title = html
                .split("<title>")
                .nth(1)
                .unwrap()
                .split("</title>")
                .next()
                .unwrap();
            assert!(title.ends_with(" · CRMS"), "{path}: {title}");
            assert!(titles.insert(title.to_owned()), "{path}: {title}");
        }
        for path in ["/sign-in", "/sign-up"] {
            assert!(
                body(app.handle(request("GET", path)).await)
                    .await
                    .contains("noindex"),
                "{path}"
            );
        }

        let robots = body(app.handle(request("GET", "/robots.txt")).await).await;
        assert!(robots.contains("Allow: /welcome") && robots.contains("Disallow: /"));
    }

    #[sqlx::test]
    async fn privacy_and_terms_are_public_and_linked_from_landing_and_sign_up(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let body = |res: topcoat::router::response::Response| async {
            let b = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&b).into_owned()
        };
        for (path, title) in [("/privacy", "Privacy · CRMS"), ("/terms", "Terms · CRMS")] {
            let res = app.handle(request("GET", path)).await;
            assert_eq!(res.status(), StatusCode::OK, "{path}");
            let html = body(res).await;
            assert!(html.contains(&format!("<title>{title}</title>")), "{path}");
            assert!(html.contains(super::legal::CONTACT_EMAIL), "{path}");
            // Workspaces keep each team's data apart (ADR 0005).
            assert!(html.contains("Members of your Workspace"), "{path}");
            assert!(!html.contains("Every signed-in User"), "{path}");
        }
        // Every service that handles what people add is named.
        let privacy = body(app.handle(request("GET", "/privacy")).await).await;
        for service in ["Vercel", "Neon", "Resend", "Gemini", "Slack or Discord"] {
            assert!(privacy.contains(service), "{service}");
        }
        for path in ["/welcome", "/sign-up"] {
            let html = body(app.handle(request("GET", path)).await).await;
            assert!(
                html.contains(r#"href="/privacy""#) && html.contains(r#"href="/terms""#),
                "{path}"
            );
        }
    }

    #[sqlx::test]
    async fn healthz_reports_whether_the_database_answers(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        assert_eq!(
            app.handle(request("GET", "/healthz")).await.status(),
            StatusCode::OK
        );
        crate::features::db::pool().close().await;
        assert_eq!(
            app.handle(request("GET", "/healthz")).await.status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[sqlx::test]
    async fn repeated_sign_ins_are_refused_before_any_password_check(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        crate::features::users::sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&body).into_owned()
        };
        for _ in 0..10 {
            let html = page(
                app.handle(form("/sign-in", "email=ana%40example.com&password=wrong"))
                    .await,
            )
            .await;
            assert!(html.contains("don&#39;t match") || html.contains("don't match"));
        }
        // The 11th attempt is refused even with the right password.
        let res = app
            .handle(form(
                "/sign-in",
                "email=ana%40example.com&password=correct+horse",
            ))
            .await;
        assert_eq!(res.status(), StatusCode::OK);
        assert!(page(res).await.contains("Too many attempts"));
        // The API shares the budget and answers 429 with Retry-After.
        let mut req = request("POST", "/api/v1/auth");
        req.headers_mut()
            .insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
        req.headers_mut().remove(header::ORIGIN);
        *req.body_mut() = Body::from(r#"{"email":"ana@example.com","password":"correct horse"}"#);
        let res = app.handle(req).await;
        assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(res.headers().contains_key(header::RETRY_AFTER));
    }

    #[sqlx::test]
    async fn every_response_carries_the_security_headers(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        // A page, an API error, a route that matches nothing, and a redirect.
        for (path, status) in [
            ("/welcome", StatusCode::OK),
            ("/api/v1/companies", StatusCode::UNAUTHORIZED),
            ("/no-such-page", StatusCode::NOT_FOUND),
            ("/", StatusCode::SEE_OTHER),
        ] {
            let res = app.handle(request("GET", path)).await;
            assert_eq!(res.status(), status, "{path}");
            let h = res.headers();
            let csp = h["content-security-policy"].to_str().unwrap();
            assert!(csp.contains("frame-ancestors 'none'"), "{path}");
            assert!(csp.contains("object-src 'none'"), "{path}");
            assert_eq!(h["x-content-type-options"], "nosniff", "{path}");
            assert_eq!(h["x-frame-options"], "DENY", "{path}");
            assert_eq!(
                h["referrer-policy"], "strict-origin-when-cross-origin",
                "{path}"
            );
            assert!(h.contains_key("strict-transport-security"), "{path}");
            assert_eq!(
                h.get_all("content-security-policy").iter().count(),
                1,
                "{path}"
            );
        }

        // An uploaded logo keeps its own sandboxed policy instead of the page one.
        let session = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );
        let id = crate::features::companies::add_company(
            workspace_of("ana@example.com").await,
            crate::features::companies::NewCompany {
                name: "Zeta".into(),
                logo: Some(("image/png".into(), b"\x89PNG".to_vec())),
                ..Default::default()
            },
        )
        .await
        .unwrap()
        .unwrap()
        .id;
        let res = app
            .handle(with(request("GET", &format!("/logos/{id}")), &session))
            .await;
        assert_eq!(res.status(), StatusCode::OK);
        let csps: Vec<_> = res
            .headers()
            .get_all("content-security-policy")
            .iter()
            .collect();
        assert_eq!(csps.len(), 1);
        assert!(csps[0].to_str().unwrap().ends_with("sandbox"));
        assert_eq!(res.headers()["x-frame-options"], "DENY");
    }

    #[sqlx::test]
    async fn signed_out_visitors_go_to_welcome_and_new_users_get_in(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());

        // GETs remember the page asked for; "/" and form posts don't need to.
        for (method, path, to) in [
            ("GET", "/", "/welcome"),
            (
                "GET",
                "/?company=apple",
                "/welcome?next=%2F%3Fcompany%3Dapple",
            ),
            ("GET", "/companies.csv", "/welcome?next=%2Fcompanies.csv"),
            ("GET", "/logos/apple", "/welcome?next=%2Flogos%2Fapple"),
            ("POST", "/companies", "/welcome"),
        ] {
            let mut req = request(method, path);
            if method == "POST" {
                // An empty but valid multipart form, so the request reaches the handler.
                req.headers_mut().insert(
                    header::CONTENT_TYPE,
                    "multipart/form-data; boundary=x".parse().unwrap(),
                );
                *req.body_mut() = Body::from("--x--\r\n");
            }
            let res = app.handle(req).await;
            assert_eq!(res.status(), StatusCode::SEE_OTHER, "{method} {path}");
            assert_eq!(res.headers()[header::LOCATION], to, "{method} {path}");
        }
        for path in [
            "/healthz",
            "/welcome",
            "/welcome?next=%2F",
            "/sign-up",
            "/sign-in",
        ] {
            assert_eq!(
                app.handle(request("GET", path)).await.status(),
                StatusCode::OK,
                "{path}"
            );
        }

        let res = app
            .handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        assert_eq!(res.headers()[header::LOCATION], "/");
        assert_eq!(
            app.handle(with(request("GET", "/"), &cookie(&res)))
                .await
                .status(),
            StatusCode::OK
        );
    }

    #[sqlx::test]
    async fn a_new_user_verifies_their_email_once_with_the_link_sent_to_them(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&body).into_owned()
        };
        // The address and token of each verify link sent so far.
        let sent = || -> Vec<(String, String)> {
            crate::features::email::OUTBOX
                .lock()
                .unwrap()
                .iter()
                .map(|(to, text)| {
                    let link = text.split_once("/verify-email?token=").unwrap().1;
                    (to.clone(), link.split_whitespace().next().unwrap().into())
                })
                .collect()
        };
        const BANNER: &str = r#"action="/verify-email/resend""#;

        let res = app
            .handle(form(
                "/sign-up",
                "name=Ana&email=Ana%40example.com&password=correct+horse",
            ))
            .await;
        let ana = cookie(&res);
        assert_eq!(sent().len(), 1, "signing up sends a link");
        assert_eq!(sent()[0].0, "ana@example.com");
        for path in ["/", "/deals", "/forecast", "/contacts", "/activities"] {
            let html = page(app.handle(with(request("GET", path), &ana)).await).await;
            assert!(html.contains(BANNER), "{path}");
        }

        // Only the hash is stored, and opening the link changes nothing until the button is
        // pressed: mail scanners open links too.
        let token = sent()[0].1.clone();
        let stored: Vec<Vec<u8>> = sqlx::query_scalar("select token_hash from email_verifications")
            .fetch_all(crate::features::db::pool())
            .await
            .unwrap();
        assert_eq!(stored.len(), 1);
        let opened = page(
            app.handle(request("GET", &format!("/verify-email?token={token}")))
                .await,
        )
        .await;
        assert!(opened.contains("Verify email"));
        assert!(
            page(app.handle(with(request("GET", "/"), &ana)).await)
                .await
                .contains(BANNER)
        );

        // An expired link and a made-up one are refused.
        let verify = |token: &str| app.handle(form("/verify-email", format!("token={token}")));
        sqlx::query("update email_verifications set expires_at = now()")
            .execute(crate::features::db::pool())
            .await
            .unwrap();
        for bad in [token.as_str(), "nonsense"] {
            let res = verify(bad).await;
            assert_eq!(res.status(), StatusCode::OK, "{bad}");
            assert!(page(res).await.contains("expired or was already used"));
        }

        // Three new links, then the limit. No email goes to the Demo User or a signed-out visitor.
        for n in 2..=4 {
            let res = app
                .handle(with(form("/verify-email/resend", ""), &ana))
                .await;
            assert_eq!(res.headers()[header::LOCATION], "/?verify=sent");
            assert_eq!(sent().len(), n);
        }
        let res = app
            .handle(with(form("/verify-email/resend", ""), &ana))
            .await;
        assert_eq!(res.headers()[header::LOCATION], "/?verify=limited");
        let demo = cookie(&app.handle(form("/demo", "")).await);
        let res = app
            .handle(with(form("/verify-email/resend", ""), &demo))
            .await;
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
        let res = app.handle(form("/verify-email/resend", "")).await;
        assert_eq!(res.headers()[header::LOCATION], "/welcome");
        assert_eq!(sent().len(), 4);
        let html = page(app.handle(with(request("GET", "/"), &demo)).await).await;
        assert!(!html.contains(BANNER));

        // A live link works once, signed out too, and ends the User's other links.
        let (first, second) = (sent()[2].1.clone(), sent()[3].1.clone());
        let res = verify(&first).await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        assert_eq!(res.headers()[header::LOCATION], "/sign-in");
        for used in [first, second] {
            assert!(
                page(verify(&used).await)
                    .await
                    .contains("expired or was already used")
            );
        }
        let html = page(app.handle(with(request("GET", "/"), &ana)).await).await;
        assert!(!html.contains(BANNER));
        // Verified already: nothing more to send.
        let res = app
            .handle(with(form("/verify-email/resend", ""), &ana))
            .await;
        assert_eq!(res.headers()[header::LOCATION], "/");
        assert_eq!(sent().len(), 4);
    }

    #[sqlx::test]
    async fn a_verified_admin_invites_and_a_new_user_joins_as_a_member(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&body).into_owned()
        };
        const FORM: &str = r#"action="/members/invite""#;
        let invite = |cookie: &str| {
            app.handle(with(
                form("/members/invite", "email=Ben%40example.com"),
                cookie,
            ))
        };
        let ana = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );

        // An unverified Admin sees no form and can't post one.
        let html = page(app.handle(with(request("GET", "/members"), &ana)).await).await;
        assert!(html.contains("Verify your email to invite") && !html.contains(FORM));
        assert_eq!(invite(&ana).await.status(), StatusCode::FORBIDDEN);
        sqlx::query("update users set email_verified_at = now()")
            .execute(crate::features::db::pool())
            .await
            .unwrap();
        assert!(
            page(app.handle(with(request("GET", "/members"), &ana)).await)
                .await
                .contains(FORM)
        );
        let res = invite(&ana).await;
        assert_eq!(res.headers()[header::LOCATION], "/members?invite=sent");
        let token = {
            let outbox = crate::features::email::OUTBOX.lock().unwrap();
            let (to, text) = outbox.last().unwrap();
            assert_eq!(to, "ben@example.com");
            let link = text.split_once("/invite?token=").unwrap().1;
            link.split_whitespace().next().unwrap().to_owned()
        };
        let link = format!("/invite?token={token}");

        // Signed out, the link goes by the landing page; a new User signs up and comes back.
        let res = app.handle(request("GET", &link)).await;
        assert_eq!(
            res.headers()[header::LOCATION],
            format!(
                "/welcome?next={}",
                crate::features::companies::encode(&link)
            )
        );
        let res = app
            .handle(form(
                "/sign-up",
                format!(
                    "name=Ben&email=ben%40example.com&password=correct+horse&next={}",
                    crate::features::companies::encode(&link)
                ),
            ))
            .await;
        assert_eq!(res.headers()[header::LOCATION], link.as_str());
        let ben = cookie(&res);
        let opened = page(app.handle(with(request("GET", &link), &ben)).await).await;
        assert!(opened.contains("Ana&#39;s Workspace") || opened.contains("Ana's Workspace"));

        // Accepting lands in Ana's Workspace as a Member, once.
        let accept = || app.handle(with(form("/invite", format!("token={token}")), &ben));
        let res = accept().await;
        assert_eq!(res.headers()[header::LOCATION], "/");
        let html = page(app.handle(with(request("GET", "/members"), &ben)).await).await;
        assert!(html.contains("ana@example.com") && html.contains("ben@example.com"));
        assert!(!html.contains(FORM));
        assert!(
            page(accept().await)
                .await
                .contains("expired or was already used")
        );

        // A Member can't invite, verified or not, and nor can the Demo User.
        sqlx::query("update users set email_verified_at = now()")
            .execute(crate::features::db::pool())
            .await
            .unwrap();
        assert_eq!(invite(&ben).await.status(), StatusCode::FORBIDDEN);
        let demo = cookie(&app.handle(form("/demo", "")).await);
        assert_eq!(invite(&demo).await.status(), StatusCode::FORBIDDEN);
    }

    #[sqlx::test]
    async fn a_forgotten_password_is_reset_once_and_ends_other_sessions(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&body).into_owned()
        };
        // The tokens of the reset links sent, once there are `n`: they go out in the background.
        let tokens = |n: usize| async move {
            for _ in 0..100 {
                let sent: Vec<String> = crate::features::email::OUTBOX
                    .lock()
                    .unwrap()
                    .iter()
                    .filter_map(|(to, text)| {
                        let link = text.split_once("/reset-password?token=")?.1;
                        assert_eq!(to, "ana@example.com");
                        Some(link.split_whitespace().next()?.to_owned())
                    })
                    .collect();
                if sent.len() >= n {
                    return sent;
                }
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
            panic!("fewer than {n} reset links sent");
        };
        let sign_in = |password: &str| {
            app.handle(form(
                "/sign-in",
                format!("email=ana%40example.com&password={password}"),
            ))
        };
        let reset = |token: &str, password: &str| {
            app.handle(form(
                "/reset-password",
                format!("token={token}&password={password}"),
            ))
        };
        let old = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );
        let (app_ref, page_ref) = (&app, &page);
        let ask = |email: &'static str| async move {
            let res = app_ref
                .handle(form("/forgot-password", format!("email={email}")))
                .await;
            assert_eq!(res.status(), StatusCode::OK);
            page_ref(res).await
        };

        // The answer is the same with and without a User, and for the Demo User.
        crate::features::users::demo_user().await.unwrap();
        let nobody = ask("nobody%40example.com").await;
        let demo = ask("demo%40crms.invalid").await;
        let ana = ask("ANA%40example.com").await;
        // From the form on: the icons above it render their attributes in a random order.
        let blank =
            |html: String, email: &str| html[html.find("<form").unwrap()..].replace(email, "");
        let nobody = blank(nobody, "nobody@example.com");
        assert!(nobody.contains("Check your email"), "{nobody}");
        assert_eq!(nobody, blank(ana, "ANA@example.com"));
        assert_eq!(nobody, blank(demo, "demo@crms.invalid"));
        ask("ana%40example.com").await;
        let sent = tokens(2).await;
        assert_eq!(sent.len(), 2);

        // Opening the link changes nothing; a short password, a made-up link and an expired one
        // are refused.
        let opened = app
            .handle(request(
                "GET",
                &format!("/reset-password?token={}", sent[0]),
            ))
            .await;
        assert!(page(opened).await.contains("New password"));
        let refused = page(reset(&sent[0], "short").await).await;
        assert!(refused.contains("Use at least 8 characters"));
        let expired = "expired or was already used";
        assert!(
            page(reset("nonsense", "battery+staple").await)
                .await
                .contains(expired)
        );
        let expiry = |to: &'static str| sqlx::query(to).execute(crate::features::db::pool());
        expiry("update password_resets set expires_at = now()")
            .await
            .unwrap();
        assert!(
            page(reset(&sent[0], "battery+staple").await)
                .await
                .contains(expired)
        );
        expiry("update password_resets set expires_at = now() + interval '1 hour'")
            .await
            .unwrap();
        assert_eq!(
            sign_in("correct+horse").await.status(),
            StatusCode::SEE_OTHER
        );

        // A live link sets the password, signs this browser in and ends every earlier session.
        let res = reset(&sent[0], "battery+staple").await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        assert_eq!(res.headers()[header::LOCATION], "/");
        let new = cookie(&res);
        let home = |session: String| app.handle(with(request("GET", "/"), &session));
        assert_eq!(home(new).await.status(), StatusCode::OK);
        assert_eq!(home(old).await.headers()[header::LOCATION], "/welcome");
        assert_eq!(sign_in("correct+horse").await.status(), StatusCode::OK);
        assert_eq!(
            sign_in("battery+staple").await.status(),
            StatusCode::SEE_OTHER
        );
        // It works once, and ends the User's other links.
        for used in &sent {
            assert!(
                page(reset(used, "third+password").await)
                    .await
                    .contains(expired)
            );
        }

        // Asked for too often, the form says so.
        ask("ana%40example.com").await;
        assert!(ask("ana%40example.com").await.contains("Too many attempts"));
    }

    #[sqlx::test]
    async fn a_user_in_two_workspaces_switches_and_only_to_their_own(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&body).into_owned()
        };
        const SWITCHER: &str = r#"action="/workspace""#;
        let mut sessions = Vec::new();
        for body in [
            "name=Ana&email=ana%40example.com&password=correct+horse",
            "name=Ben&email=ben%40example.com&password=battery+staple",
        ] {
            sessions.push(cookie(&app.handle(form("/sign-up", body)).await));
        }
        let ben = &sessions[1];
        let members = || app.handle(with(request("GET", "/members"), ben));
        assert!(!page(members().await).await.contains(SWITCHER));

        let anas = workspace_of("ana@example.com").await;
        sqlx::query(
            "insert into memberships (workspace_id, user_id, role)
             select $1, id, 'member' from users where email = 'ben@example.com'",
        )
        .bind(anas.0)
        .execute(crate::features::db::pool())
        .await
        .unwrap();
        let html = page(members().await).await;
        assert!(html.contains(SWITCHER), "{html}");
        assert!(html.contains("Ana&#39;s Workspace") || html.contains("Ana's Workspace"));
        assert!(!html.contains("ana@example.com"));

        let switch = |id: i64| app.handle(with(form("/workspace", format!("workspace={id}")), ben));
        let res = switch(anas.0).await;
        assert_eq!(res.headers()[header::LOCATION], "/");
        assert!(page(members().await).await.contains("ana@example.com"));

        // The Demo Workspace isn't Ben's: refused, and he stays in Ana's.
        let demo = crate::features::db::demo_workspace().await.unwrap();
        assert_eq!(switch(demo.0).await.status(), StatusCode::FORBIDDEN);
        assert!(page(members().await).await.contains("ana@example.com"));
    }

    #[sqlx::test]
    async fn a_hidden_sidebar_stays_hidden_on_the_next_page(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let session = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );
        for (cookies, hidden) in [
            (session.clone(), false),
            (format!("{session}; nav=closed"), true),
        ] {
            let res = app.handle(with(request("GET", "/deals"), &cookies)).await;
            let html = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            let html = String::from_utf8_lossy(&html);
            assert_eq!(html.contains(r#"class="nav-closed""#), hidden, "{cookies}");
        }
    }

    #[sqlx::test]
    async fn each_user_is_the_current_user_of_their_own_session(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let mut sessions = Vec::new();
        for body in [
            "name=Ana&email=ana%40example.com&password=correct+horse",
            "name=Ben&email=ben%40example.com&password=battery+staple",
        ] {
            sessions.push(cookie(&app.handle(form("/sign-up", body)).await));
        }
        for (session, (me, other)) in sessions.iter().zip([("Ana", "Ben"), ("Ben", "Ana")]) {
            // Their own profile opens with their name and email; the other's name is nowhere.
            let res = app
                .handle(with(request("GET", &format!("/?profile={me}")), session))
                .await;
            let html = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            let html = String::from_utf8_lossy(&html);
            assert!(html.contains(&format!("Open profile for {me}")), "{me}");
            assert!(html.contains("My Profile"), "{me}");
            assert!(
                html.contains(&format!("{}@example.com", me.to_lowercase())),
                "{me}"
            );
            assert!(!html.contains(other), "{me}");
        }
    }

    #[sqlx::test]
    async fn companies_api_returns_the_table_rows_for_the_same_query(db: sqlx::PgPool) {
        use crate::features::companies::{
            ACTIVITY_WINDOWS, Filters, SortKey, Tag, Team, companies, filter_companies, owners,
        };
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());

        let res = app.handle(request("GET", "/api/v1/companies")).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

        let token = api_token(&app).await;
        let demo = look_at_the_demo_workspace().await;
        let owners = owners(demo).await.unwrap();
        let mut cases: Vec<Filters> = SortKey::ALL
            .into_iter()
            .map(|sort| Filters {
                sort,
                ..Filters::default()
            })
            .collect();
        cases.push(Filters::parse(
            None,
            Some("Noah Lee"),
            None,
            None,
            None,
            None,
            &owners,
        ));
        cases.extend(Team::ALL.into_iter().map(|team| Filters {
            team: Some(team),
            ..Filters::default()
        }));
        cases.extend(Tag::ALL.into_iter().map(|tag| {
            if tag.is_segment() {
                Filters {
                    segment: Some(tag),
                    ..Filters::default()
                }
            } else {
                Filters {
                    stage: Some(tag),
                    ..Filters::default()
                }
            }
        }));
        cases.extend(ACTIVITY_WINDOWS.into_iter().map(|window| Filters {
            window,
            ..Filters::default()
        }));
        for filters in cases {
            // The page's own query string, pointed at the API.
            let path = filters.href().replacen('/', "/api/v1/companies", 1);
            let res = app.handle(bearer(request("GET", &path), &token)).await;
            assert_eq!(res.status(), StatusCode::OK, "{path}");
            let rows = json(res).await;
            let ids: Vec<_> = rows
                .as_array()
                .unwrap()
                .iter()
                .map(|r| r["id"].as_str().unwrap())
                .collect();
            let want: Vec<_> = filter_companies(companies(demo).await.unwrap(), &filters, &owners)
                .into_iter()
                .map(|c| c.id)
                .collect();
            assert_eq!(ids, want, "{path}");
        }
    }

    #[sqlx::test]
    async fn the_demo_opens_from_the_landing_page_and_changes_nothing(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&body).into_owned()
        };
        assert!(
            page(app.handle(request("GET", "/welcome")).await)
                .await
                .contains(r#"action="/demo""#)
        );

        let res = app.handle(form("/demo", "")).await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        assert_eq!(res.headers()[header::LOCATION], "/");
        let demo = cookie(&res);
        let home = page(app.handle(with(request("GET", "/"), &demo)).await).await;
        assert!(home.contains("Open profile for Demo User"));
        assert!(home.contains("Sign up to add") && !home.contains(r#"id="new-company""#));

        // Adding a Company is refused, and none is added.
        let demo_workspace = crate::features::db::demo_workspace().await.unwrap();
        let stored = || crate::features::companies::companies(demo_workspace);
        let before = stored().await.unwrap().len();
        assert_eq!(before, crate::features::companies::COMPANIES.len());
        let mut add = request("POST", "/companies");
        add.headers_mut().insert(
            header::CONTENT_TYPE,
            "multipart/form-data; boundary=x".parse().unwrap(),
        );
        *add.body_mut() = Body::from(
            "--x\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nSpam\r\n--x--\r\n",
        );
        assert_eq!(
            app.handle(with(add, &demo)).await.status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(stored().await.unwrap().len(), before);

        // A second click is the same Demo User; no password signs in as them, and nobody can
        // sign up with their email.
        assert_eq!(
            crate::features::users::demo_user().await.unwrap(),
            crate::features::users::demo_user().await.unwrap()
        );
        for password in ["!", "", "demo"] {
            assert!(
                crate::features::users::sign_in(crate::features::users::DEMO_EMAIL, password)
                    .await
                    .unwrap()
                    .is_none()
            );
        }
        assert!(
            crate::features::users::sign_up(
                "Mallory",
                crate::features::users::DEMO_EMAIL,
                "correct horse"
            )
            .await
            .unwrap()
            .is_err()
        );

        // The sign-up page stays open to the Demo User, so they can make a real account.
        assert_eq!(
            app.handle(with(request("GET", "/sign-up"), &demo))
                .await
                .status(),
            StatusCode::OK
        );
    }

    #[sqlx::test]
    async fn a_member_of_one_workspace_cant_read_or_change_anothers_companies(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let status = res.status();
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            (status, String::from_utf8_lossy(&body).into_owned())
        };
        let ana = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );
        let ben = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ben&email=ben%40example.com&password=battery+staple",
            ))
            .await,
        );

        // A new Workspace starts empty, offering to add the first Company.
        let (_, home) = page(app.handle(with(request("GET", "/"), &ana)).await).await;
        assert!(home.contains("No companies yet"));
        assert!(!home.contains("Apple"));

        // Ana adds one through the New Company form; she is its Owner.
        let mut add = request("POST", "/companies");
        add.headers_mut().insert(
            header::CONTENT_TYPE,
            "multipart/form-data; boundary=x".parse().unwrap(),
        );
        *add.body_mut() = Body::from(concat!(
            "--x\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nAcme Rockets\r\n",
            "--x\r\nContent-Disposition: form-data; name=\"owner\"\r\n\r\nNoah Lee\r\n",
            "--x\r\nContent-Disposition: form-data; name=\"logo\"; filename=\"a.png\"\r\n",
            "Content-Type: image/png\r\n\r\nPNG\r\n--x--\r\n",
        ));
        assert_eq!(
            app.handle(with(add, &ana)).await.status(),
            StatusCode::SEE_OTHER
        );
        let id = "acme-rockets-1";
        let (_, home) = page(app.handle(with(request("GET", "/"), &ana)).await).await;
        assert!(home.contains("Acme Rockets") && !home.contains("No companies yet"));
        assert!(home.contains("Open Ana profile"));
        for path in [
            format!("/?company={id}"),
            "/companies.csv".to_owned(),
            format!("/logos/{id}"),
        ] {
            let (status, body) = page(app.handle(with(request("GET", &path), &ana)).await).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(
                path.starts_with("/logos") || body.contains("Acme Rockets"),
                "{path}"
            );
        }

        // Ben sees none of it.
        for path in ["/", &format!("/?company={id}"), "/companies.csv"] {
            let (status, body) = page(app.handle(with(request("GET", path), &ben)).await).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(!body.contains("Acme Rockets"), "{path}");
        }
        assert_eq!(
            app.handle(with(request("GET", &format!("/logos/{id}")), &ben))
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
        let res = app
            .handle(json_post(
                "/api/v1/auth",
                r#"{"email":"ben@example.com","password":"battery staple"}"#,
            ))
            .await;
        let token = json(res).await["token"].as_str().unwrap().to_owned();
        let list = json(
            app.handle(bearer(request("GET", "/api/v1/companies"), &token))
                .await,
        )
        .await;
        assert_eq!(list, serde_json::json!([]));
        assert_eq!(
            app.handle(bearer(
                request("GET", &format!("/api/v1/companies/{id}")),
                &token
            ))
            .await
            .status(),
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            app.handle(bearer(request("GET", "/api/v1/owners/Ana"), &token))
                .await
                .status(),
            StatusCode::NOT_FOUND
        );

        // The demo still shows the 18 built-in Companies, and not Ana's.
        let demo = cookie(&app.handle(form("/demo", "")).await);
        let (_, home) = page(app.handle(with(request("GET", "/"), &demo)).await).await;
        // One checkbox per row, and one that selects them all.
        assert_eq!(home.matches("aria-label=\"Select ").count(), 18 + 1);
        assert!(home.contains("Apple") && !home.contains("Acme Rockets"));
    }

    #[sqlx::test]
    async fn a_workspaces_deals_stay_on_its_own_board_forecast_and_badge(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            String::from_utf8_lossy(&body).into_owned()
        };
        // The Deals Board badge: the first number after its label.
        let badge = |html: &str| -> String {
            html.split(">Deals Board</span>")
                .nth(1)
                .unwrap()
                .split('<')
                .map(|s| s.rsplit('>').next().unwrap().trim())
                .find(|s| !s.is_empty())
                .unwrap()
                .to_owned()
        };
        let ana = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );
        let ben = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ben&email=ben%40example.com&password=battery+staple",
            ))
            .await,
        );
        let mut add = request("POST", "/companies");
        add.headers_mut().insert(
            header::CONTENT_TYPE,
            "multipart/form-data; boundary=x".parse().unwrap(),
        );
        *add.body_mut() = Body::from(concat!(
            "--x\r\nContent-Disposition: form-data; name=\"name\"\r\n\r\nAcme Rockets\r\n",
            "--x\r\nContent-Disposition: form-data; name=\"deals\"\r\n\r\n3\r\n",
            "--x\r\nContent-Disposition: form-data; name=\"pipeline\"\r\n\r\n90000\r\n--x--\r\n",
        ));
        assert_eq!(
            app.handle(with(add, &ana)).await.status(),
            StatusCode::SEE_OTHER
        );

        // Ana's Company adds up from its three Deals.
        let acme = crate::features::companies::company_by_id(
            workspace_of("ana@example.com").await,
            "acme-rockets-1",
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!((acme.open_deals, acme.pipeline_value), (3, 90_000));
        let home = page(app.handle(with(request("GET", "/"), &ana)).await).await;
        assert!(home.contains("90,000"));

        let board = page(app.handle(with(request("GET", "/deals"), &ana)).await).await;
        assert!(board.contains("Acme Rockets") && !board.contains("Apple"));
        assert_eq!(badge(&board), "3");
        let forecast = page(app.handle(with(request("GET", "/forecast"), &ana)).await).await;
        assert!(forecast.contains("$90,000"));

        // Ben sees none of them.
        let board = page(app.handle(with(request("GET", "/deals"), &ben)).await).await;
        assert!(!board.contains("Acme Rockets"));
        assert_eq!(badge(&board), "0");
        let forecast = page(app.handle(with(request("GET", "/forecast"), &ben)).await).await;
        assert!(!forecast.contains("$90,000") && forecast.contains("No Deals close this quarter."));

        // The demo keeps its 90 open Deals, without Ana's.
        let demo = cookie(&app.handle(form("/demo", "")).await);
        let board = page(app.handle(with(request("GET", "/deals"), &demo)).await).await;
        assert_eq!(badge(&board), "90");
        assert!(board.contains("Apple") && !board.contains("Acme Rockets"));
    }

    #[sqlx::test]
    async fn api_auth_trades_a_password_for_a_token_the_api_needs(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        // A browser session cookie doesn't open the API: only a bearer token does.
        let browser = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );

        // A wrong password and an unknown email get the same 401, with no token.
        for body in [
            r#"{"email":"ana@example.com","password":"wrong horse"}"#,
            r#"{"email":"nobody@example.com","password":"correct horse"}"#,
        ] {
            let res = app.handle(json_post("/api/v1/auth", body)).await;
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{body}");
        }

        let list = || request("GET", "/api/v1/companies");
        let token = api_token(&app).await;
        for (req, status) in [
            (list(), StatusCode::UNAUTHORIZED),
            (with(list(), &browser), StatusCode::UNAUTHORIZED),
            (bearer(list(), "not-a-token"), StatusCode::UNAUTHORIZED),
            (bearer(list(), &token), StatusCode::OK),
        ] {
            assert_eq!(app.handle(req).await.status(), status);
        }

        // The token is a session: once its row is gone, it opens nothing.
        sqlx::query("delete from sessions")
            .execute(crate::features::db::pool())
            .await
            .unwrap();
        assert_eq!(
            app.handle(bearer(list(), &token)).await.status(),
            StatusCode::UNAUTHORIZED
        );
    }

    #[sqlx::test]
    async fn api_serves_detail_owner_and_notifications_and_persists_reads(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let token = api_token(&app).await;
        look_at_the_demo_workspace().await;
        let get = |path: &str| bearer(request("GET", path), &token);
        let post = |path: &str| bearer(request("POST", path), &token);

        // Every endpoint needs the token.
        for (method, path) in [
            ("GET", "/api/v1/companies/apple"),
            ("GET", "/api/v1/owners/Noah%20Lee"),
            ("GET", "/api/v1/notifications"),
            ("POST", "/api/v1/notifications/1/read"),
            ("POST", "/api/v1/notifications/read"),
        ] {
            let res = app.handle(request(method, path)).await;
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{method} {path}");
        }

        let apple = json(app.handle(get("/api/v1/companies/apple")).await).await;
        assert_eq!(apple["name"], "Apple");
        assert!(
            apple["owner"]["email"]
                .as_str()
                .unwrap()
                .ends_with("@crm.com")
        );
        assert_eq!(apple["score_cards"].as_array().unwrap().len(), 3);
        assert!(apple["pipeline_health"]["evaluation"].as_u64().unwrap() > 0);
        assert!(apple["activity"]["total"].as_u64().unwrap() > 0);

        let noah = json(app.handle(get("/api/v1/owners/Noah%20Lee")).await).await;
        let accounts = noah["accounts"].as_array().unwrap();
        assert_eq!(noah["name"], "Noah Lee");
        assert_eq!(noah["totals"]["accounts"], accounts.len());
        assert!(!accounts.is_empty() && accounts.iter().all(|a| a["owner"] == "Noah Lee"));

        for path in ["/api/v1/companies/nope", "/api/v1/owners/Nobody"] {
            assert_eq!(
                app.handle(get(path)).await.status(),
                StatusCode::NOT_FOUND,
                "{path}"
            );
        }

        let list = json(app.handle(get("/api/v1/notifications")).await).await;
        let list = list.as_array().unwrap();
        assert_eq!(list.len(), 7);
        assert_eq!(list[0]["unread"], true);
        assert_eq!(list[0]["company_name"], "Microsoft");

        let first = format!("/api/v1/notifications/{}/read", list[0]["id"]);
        assert_eq!(
            app.handle(post(&first)).await.status(),
            StatusCode::NO_CONTENT
        );
        assert_eq!(
            app.handle(post("/api/v1/notifications/999/read"))
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
        let list = json(app.handle(get("/api/v1/notifications")).await).await;
        assert_eq!(list[0]["unread"], false);
        assert_eq!(list[1]["unread"], true);

        assert_eq!(
            app.handle(post("/api/v1/notifications/read"))
                .await
                .status(),
            StatusCode::NO_CONTENT
        );
        let list = json(app.handle(get("/api/v1/notifications")).await).await;
        assert!(
            list.as_array()
                .unwrap()
                .iter()
                .all(|n| n["unread"] == false)
        );
    }

    #[sqlx::test]
    async fn mcp_tools_need_a_token_and_stay_in_its_workspace(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let send = |message: serde_json::Value| {
            let mut req = json_post("/mcp", "");
            req.headers_mut().insert(
                header::ACCEPT,
                "application/json, text/event-stream".parse().unwrap(),
            );
            // A public host, as in production.
            req.headers_mut()
                .insert(header::HOST, "crms.example.com".parse().unwrap());
            *req.body_mut() = Body::from(message.to_string());
            req
        };
        let list = || send(serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}));

        // No token, a bad one, and a browser session are refused.
        let browser = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ben&email=ben%40example.com&password=battery+staple",
            ))
            .await,
        );
        for req in [
            list(),
            bearer(list(), "not-a-token"),
            with(list(), &browser),
        ] {
            assert_eq!(app.handle(req).await.status(), StatusCode::UNAUTHORIZED);
        }
        // There is no event stream to open; clients expect a 405.
        assert_eq!(
            app.handle(request("GET", "/mcp")).await.status(),
            StatusCode::METHOD_NOT_ALLOWED
        );

        let ana = api_token(&app).await;
        let res = app
            .handle(json_post(
                "/api/v1/auth",
                r#"{"email":"ben@example.com","password":"battery staple"}"#,
            ))
            .await;
        let ben = json(res).await["token"].as_str().unwrap().to_owned();
        let tools = json(app.handle(bearer(list(), &ana)).await).await;
        let mut names: Vec<_> = tools["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        names.sort_unstable();
        assert_eq!(
            names,
            [
                "get_company",
                "list_activities",
                "log_activity",
                "search_companies"
            ]
        );

        // Calls a tool: whether it failed, and its text.
        let call = async |token: &str, name: &str, arguments: serde_json::Value| {
            let message = serde_json::json!({
                "jsonrpc": "2.0", "id": 1, "method": "tools/call",
                "params": {"name": name, "arguments": arguments},
            });
            let res = app.handle(bearer(send(message), token)).await;
            assert_eq!(res.status(), StatusCode::OK, "{name}");
            let result = json(res).await["result"].take();
            (
                result["isError"] == true,
                result["content"][0]["text"].as_str().unwrap().to_owned(),
            )
        };
        let id = crate::features::companies::add_company(
            workspace_of("ana@example.com").await,
            crate::features::companies::NewCompany {
                name: "Acme Rockets".into(),
                segment: "Enterprise".into(),
                stage: "Pilot".into(),
                owner: "Ana".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap()
        .unwrap()
        .id;

        let search = serde_json::json!({"name": "acme"});
        let (_, found) = call(&ana, "search_companies", search.clone()).await;
        assert!(found.contains(&id) && found.contains("Acme Rockets"));
        let (_, none) = call(&ana, "search_companies", serde_json::json!({"name": "zz"})).await;
        assert_eq!(none, "[]");
        let one = serde_json::json!({"id": id});
        let (failed, detail) = call(&ana, "get_company", one.clone()).await;
        assert!(!failed && detail.contains("pipeline_health"));

        // Without a date it is logged on the app's today; a later one is refused, saying why.
        let log = serde_json::json!({"company": id, "type": "Call", "about": "Pricing"});
        let mut late = log.clone();
        late["date"] = "2999-01-01".into();
        let (failed, why) = call(&ana, "log_activity", late).await;
        assert!(failed && why.contains(crate::features::companies::TODAY));
        let (failed, _) = call(&ana, "log_activity", log.clone()).await;
        assert!(!failed);
        let of = serde_json::json!({"company": id});
        let (_, listed) = call(&ana, "list_activities", of.clone()).await;
        let listed: serde_json::Value = serde_json::from_str(&listed).unwrap();
        assert_eq!(listed.as_array().unwrap().len(), 1);
        assert_eq!(listed[0]["about"], "Pricing");
        assert_eq!(listed[0]["date"], crate::features::companies::TODAY);

        // Ben's token reaches none of it, and logs nothing there.
        assert_eq!(call(&ben, "search_companies", search).await.1, "[]");
        for (tool, arguments) in [
            ("get_company", one),
            ("list_activities", of),
            ("log_activity", log),
        ] {
            let (failed, text) = call(&ben, tool, arguments).await;
            assert!(failed && !text.contains("Acme"), "{tool}: {text}");
        }
        assert_eq!(
            call(&ben, "list_activities", serde_json::json!({})).await.1,
            "[]"
        );
        let stored: i64 =
            sqlx::query_scalar("select count(*) from activities where company_id = $1")
                .bind(&id)
                .fetch_one(crate::features::db::pool())
                .await
                .unwrap();
        assert_eq!(stored, 1);

        // The Demo User reads but can't write.
        let demo = topcoat::session::Token::random();
        crate::features::users::start_session(
            crate::features::users::demo_user().await.unwrap(),
            &demo.hash()[..],
            std::time::SystemTime::now() + std::time::Duration::from_secs(60),
        )
        .await
        .unwrap();
        let (failed, _) = call(
            &demo.encode(),
            "log_activity",
            serde_json::json!({"company": "apple", "type": "Call", "about": "Pricing"}),
        )
        .await;
        assert!(failed);
    }

    /// Signs in Ana through `/api/v1/auth`, signing her up first if needed, and returns the token.
    #[sqlx::test]
    async fn a_signed_inbound_call_is_saved_raw_and_only_its_workspace_sees_it(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let page = |res: topcoat::router::response::Response| async {
            let status = res.status();
            let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
                .await
                .unwrap();
            (status, String::from_utf8_lossy(&body).into_owned())
        };
        let ana = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ana&email=ana%40example.com&password=correct+horse",
            ))
            .await,
        );
        let ben = cookie(
            &app.handle(form(
                "/sign-up",
                "name=Ben&email=ben%40example.com&password=battery+staple",
            ))
            .await,
        );
        let call = |body: &'static str, signature: Option<String>| {
            let mut req = request("POST", "/api/v1/intake/calls");
            req.headers_mut().remove(header::ORIGIN);
            if let Some(s) = signature {
                req.headers_mut()
                    .insert("x-signature-256", s.parse().unwrap());
            }
            *req.body_mut() = Body::from(body);
            req
        };
        let body = r#"{"caller":"+63 917 555 0100","transcript":"Hi, it's Mia from Acme."}"#;
        let sign = crate::features::intake::sign;

        // Unconfigured, the webhook isn't there.
        assert_eq!(
            app.handle(call(body, Some(sign("s3cret", body.as_bytes()))))
                .await
                .status(),
            StatusCode::NOT_FOUND
        );
        let workspace = workspace_of("ana@example.com").await;
        // SAFETY: nextest runs each test in its own process, and nothing else reads the
        // environment while these are set.
        unsafe {
            std::env::set_var("INTAKE_SECRET", "s3cret");
            std::env::set_var("INTAKE_WORKSPACE_ID", workspace.0.to_string());
        }

        let stored = || async {
            sqlx::query_as::<_, (String, String, i64)>(
                "select payload::text, status, workspace_id from inbound_calls",
            )
            .fetch_all(crate::features::db::pool())
            .await
            .unwrap()
        };
        for signature in [
            None,
            Some(sign("wrong", body.as_bytes())),
            Some(sign("s3cret", b"{}")),
        ] {
            let res = app.handle(call(body, signature)).await;
            assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
        }
        assert!(stored().await.is_empty());
        let not_json = "caller: +63";
        assert_eq!(
            app.handle(call(not_json, Some(sign("s3cret", not_json.as_bytes()))))
                .await
                .status(),
            StatusCode::BAD_REQUEST
        );
        assert!(stored().await.is_empty());

        let res = app
            .handle(call(body, Some(sign("s3cret", body.as_bytes()))))
            .await;
        assert_eq!(res.status(), StatusCode::ACCEPTED);
        let rows = stored().await;
        assert_eq!(rows.len(), 1);
        let (payload, status, in_workspace) = &rows[0];
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(payload).unwrap(),
            serde_json::from_str::<serde_json::Value>(body).unwrap()
        );
        assert_eq!((status.as_str(), *in_workspace), ("received", workspace.0));

        // Ana is a Member of the intake Workspace: the sidebar links to Intake, which lists it.
        let (status, html) = page(app.handle(with(request("GET", "/intake"), &ana)).await).await;
        assert_eq!(status, StatusCode::OK);
        assert!(html.contains("+63 917 555 0100") && html.contains("Received"));

        // The LLM reads it: a Call Activity on Acme shows at /activities, the summary at /intake.
        sqlx::query(
            "insert into companies (workspace_id, id, name, owner, win_probability,
                 interaction_date, interaction_type, tags)
             values ($1, 'acme', 'Acme Rockets', 'Ana', 50, '2026-01-01', 'Call', '{Enterprise}')",
        )
        .bind(workspace.0)
        .execute(crate::features::db::pool())
        .await
        .unwrap();
        crate::features::llm::REPLIES.lock().unwrap().push(Ok(
            r#"{"company":"acme","topic":"Discovery","contact":{"name":"Mia"},"summary":"Mia wants a demo.","next_step":""}"#.to_owned(),
        ));
        let id: i64 = sqlx::query_scalar("select id from inbound_calls")
            .fetch_one(crate::features::db::pool())
            .await
            .unwrap();
        // The first attempt fails with that reply taken; Ana replays the Call from the page.
        let good = crate::features::llm::REPLIES.lock().unwrap().remove(0);
        crate::features::intake::process(id).await.unwrap();
        let (_, html) = page(app.handle(with(request("GET", "/intake"), &ana)).await).await;
        let replay = format!("/intake/{id}/replay");
        assert!(html.contains("Failed, will retry") && html.contains("no reply queued"));
        assert!(html.contains(&replay));
        crate::features::llm::REPLIES.lock().unwrap().push(good);
        let status = |who: &str, path: &str| {
            let req = with(form(path, ""), who);
            async { app.handle(req).await.status() }
        };
        assert_eq!(status(&ben, &replay).await, StatusCode::NOT_FOUND);
        assert_eq!(
            status(&ana, "/intake/999999/replay").await,
            StatusCode::NOT_FOUND
        );
        assert_eq!(status(&ana, &replay).await, StatusCode::SEE_OTHER);

        // The scheduled route: off without a secret, then only with it.
        let cron = |token: &str| {
            let mut req = request("GET", "/api/v1/intake/retry");
            req.headers_mut().insert(
                header::AUTHORIZATION,
                format!("Bearer {token}").parse().unwrap(),
            );
            async { app.handle(req).await.status() }
        };
        assert_eq!(cron("cr0n").await, StatusCode::NOT_FOUND);
        // SAFETY: as above.
        unsafe { std::env::set_var("CRON_SECRET", "cr0n") };
        assert_eq!(cron("wrong").await, StatusCode::UNAUTHORIZED);
        assert_eq!(cron("cr0n").await, StatusCode::NO_CONTENT);
        let (_, feed) = page(app.handle(with(request("GET", "/activities"), &ana)).await).await;
        assert!(
            feed.contains("Acme Rockets") && feed.contains("Discovery"),
            "{feed}"
        );
        let (_, html) = page(app.handle(with(request("GET", "/intake"), &ana)).await).await;
        assert!(html.contains("Processed") && html.contains("Mia wants a demo."));
        let (_, home) = page(app.handle(with(request("GET", "/"), &ana)).await).await;
        assert!(home.contains(r#"href="/intake""#));
        // A later Call left waiting: the scheduled route alerts, and the alert links to Intake.
        const ALERT: &str = "none has been processed for 2 hours";
        assert!(!home.contains(ALERT));
        sqlx::raw_sql(
            "update inbound_calls set received_at = received_at - interval '4 hours',
                 processed_at = processed_at - interval '4 hours';
             insert into inbound_calls (workspace_id, payload, received_at)
                 select workspace_id, '{}', now() - interval '3 hours' from inbound_calls;",
        )
        .execute(crate::features::db::pool())
        .await
        .unwrap();
        assert_eq!(cron("cr0n").await, StatusCode::NO_CONTENT);
        let (_, home) = page(app.handle(with(request("GET", "/contacts"), &ana)).await).await;
        let item = home.split("<li").find(|li| li.contains(ALERT)).unwrap();
        assert!(item.contains(r#"href="/intake""#), "{item}");
        // Ben isn't: no link, and the page isn't there.
        let (status, html) = page(app.handle(with(request("GET", "/intake"), &ben)).await).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(!html.contains("+63 917 555 0100"));
        let (_, home) = page(app.handle(with(request("GET", "/"), &ben)).await).await;
        assert!(!home.contains(r#"href="/intake""#));
    }

    async fn api_token(app: &topcoat::router::Router) -> String {
        let _ = crate::features::users::sign_up("Ana", "ana@example.com", "correct horse").await;
        let res = app
            .handle(json_post(
                "/api/v1/auth",
                r#"{"email":"ana@example.com","password":"correct horse"}"#,
            ))
            .await;
        assert_eq!(res.status(), StatusCode::OK);
        json(res).await["token"].as_str().unwrap().to_owned()
    }

    /// The Workspace a User signed up with.
    async fn workspace_of(email: &str) -> crate::features::db::WorkspaceId {
        crate::features::db::WorkspaceId(
            sqlx::query_scalar(
                "select m.workspace_id from memberships m join users u on u.id = m.user_id
                 where u.email = $1",
            )
            .bind(email)
            .fetch_one(crate::features::db::pool())
            .await
            .unwrap(),
        )
    }

    /// Makes Ana a Member of the Demo Workspace and points every session at it, so the API
    /// serves the built-in Companies; returns its id.
    async fn look_at_the_demo_workspace() -> crate::features::db::WorkspaceId {
        let demo = crate::features::db::demo_workspace().await.unwrap();
        let pool = crate::features::db::pool();
        sqlx::query(
            "insert into memberships (workspace_id, user_id, role)
             select $1, id, 'member' from users where email = 'ana@example.com'",
        )
        .bind(demo.0)
        .execute(pool)
        .await
        .unwrap();
        sqlx::query("update sessions set workspace_id = $1")
            .bind(demo.0)
            .execute(pool)
            .await
            .unwrap();
        demo
    }

    /// A JSON POST the way the mobile app sends it: no Origin header.
    fn json_post(path: &str, body: &'static str) -> topcoat::router::request::Request {
        let mut req = request("POST", path);
        req.headers_mut().remove(header::ORIGIN);
        req.headers_mut()
            .insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
        *req.body_mut() = Body::from(body);
        req
    }

    fn bearer(
        mut req: topcoat::router::request::Request,
        token: &str,
    ) -> topcoat::router::request::Request {
        req.headers_mut().insert(
            header::AUTHORIZATION,
            format!("Bearer {token}").parse().unwrap(),
        );
        req
    }

    async fn json(res: topcoat::router::response::Response) -> serde_json::Value {
        let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        serde_json::from_slice(&body).unwrap()
    }

    fn form(path: &str, body: impl Into<Body>) -> topcoat::router::request::Request {
        let mut req = request("POST", path);
        req.headers_mut().insert(
            header::CONTENT_TYPE,
            "application/x-www-form-urlencoded".parse().unwrap(),
        );
        *req.body_mut() = body.into();
        req
    }

    /// The session cookie a response sets, as a `Cookie` header value.
    fn cookie(res: &topcoat::router::response::Response) -> String {
        let set = res.headers()[header::SET_COOKIE].to_str().unwrap();
        set.split(';').next().unwrap().to_owned()
    }

    fn with(
        mut req: topcoat::router::request::Request,
        cookie: &str,
    ) -> topcoat::router::request::Request {
        req.headers_mut()
            .insert(header::COOKIE, cookie.parse().unwrap());
        req
    }

    #[sqlx::test]
    async fn a_member_adds_and_moves_a_deal_and_nobody_else_can(db: sqlx::PgPool) {
        use crate::features::{companies::company_by_id, db::WorkspaceId, deals};
        crate::features::db::init(db.clone()).await.unwrap();
        let app = routes(assets());
        let sign_up = |body: &'static str| app.handle(form("/sign-up", body));
        let ana = cookie(&sign_up("name=Ana&email=ana%40example.com&password=correct+horse").await);
        let ben =
            cookie(&sign_up("name=Ben&email=ben%40example.com&password=battery+staple").await);
        let ws = WorkspaceId(
            sqlx::query_scalar(
                "select workspace_id from memberships m join users u on u.id = m.user_id
                 where u.email = 'ana@example.com'",
            )
            .fetch_one(&db)
            .await
            .unwrap(),
        );
        let acme = crate::features::companies::add_company(
            ws,
            crate::features::companies::NewCompany {
                name: "Acme".into(),
                ..Default::default()
            },
        )
        .await
        .unwrap()
        .unwrap();
        let add = "company=acme-1&name=Big+one&value=5000&win=80&date=2026-10-01&phase=Discovery&owner=Ana";
        let status = |path: &'static str, body: &'static str, who: String| {
            let res = app.handle(with(form(path, body), &who));
            async { res.await.status() }
        };

        // Ben's own Owner, so only the Company is another Workspace's.
        let theirs = "company=acme-1&name=x&value=1&win=1&date=2026-10-01&phase=Won&owner=Ben";
        assert_eq!(
            status("/deals", theirs, ben.clone()).await,
            StatusCode::NOT_FOUND
        );
        assert_eq!(
            status("/deals", add, ana.clone()).await,
            StatusCode::SEE_OTHER
        );
        let bad = "company=acme-1&name=x&value=-1&win=80&date=2026-02-31&phase=Discovery&owner=Ana";
        assert_eq!(
            status("/deals", bad, ana.clone()).await,
            StatusCode::BAD_REQUEST
        );
        let added = deals::deals(ws).await.unwrap();
        let deal = added.iter().find(|d| d.name == "Big one").unwrap();
        assert_eq!(
            (deal.value, deal.win_probability(), &deal.owner[..]),
            (5000, 80, "Ana")
        );
        let company = company_by_id(ws, &acme.id).await.unwrap().unwrap();
        assert_eq!(
            (company.open_deals, company.pipeline_value),
            (acme.open_deals + 1, 5000)
        );

        let path: &'static str = format!("/deals/{}/phase", deal.id).leak();
        assert_eq!(status(path, "phase=Won", ben).await, StatusCode::NOT_FOUND);
        assert_eq!(
            status(path, "phase=Won", ana.clone()).await,
            StatusCode::SEE_OTHER
        );
        let company = company_by_id(ws, &acme.id).await.unwrap().unwrap();
        assert_eq!(
            (company.open_deals, company.pipeline_value),
            (acme.open_deals, 0)
        );
        // The close date's quarter, which counts it as Won.
        let res = app
            .handle(with(request("GET", "/forecast?quarter=2026-Q4"), &ana))
            .await;
        let body = topcoat::router::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        assert!(String::from_utf8_lossy(&body).contains("$5,000"));
        // Past the last quarter the Forecast offers.
        let late = "company=acme-1&name=x&value=1&win=1&date=2028-01-01&phase=Won&owner=Ana";
        assert_eq!(
            status("/deals", late, ana.clone()).await,
            StatusCode::BAD_REQUEST
        );
        let demo = cookie(&app.handle(form("/demo", "")).await);
        assert_eq!(
            status("/deals", add, demo.clone()).await,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            status(path, "phase=Lost", demo).await,
            StatusCode::FORBIDDEN
        );
        let won = deals::deals(ws).await.unwrap();
        assert!(
            won.iter()
                .any(|d| d.name == "Big one" && d.phase == deals::Phase::Won)
        );
    }

    #[sqlx::test]
    async fn a_member_adds_and_edits_a_contact_and_nobody_else_can(db: sqlx::PgPool) {
        use crate::features::{
            companies::{NewCompany, add_company},
            contacts::contacts,
        };
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let sign_up = |body: &'static str| app.handle(form("/sign-up", body));
        let ana = cookie(&sign_up("name=Ana&email=ana%40example.com&password=correct+horse").await);
        let ben =
            cookie(&sign_up("name=Ben&email=ben%40example.com&password=battery+staple").await);
        let (ws, bens) = (
            workspace_of("ana@example.com").await,
            workspace_of("ben@example.com").await,
        );
        // Ids acme-1, globex-2 and Ben's initech-1.
        for (workspace, name) in [(ws, "Acme"), (ws, "Globex"), (bens, "Initech")] {
            let company = NewCompany {
                name: name.into(),
                ..Default::default()
            };
            add_company(workspace, company).await.unwrap().unwrap();
        }
        let status = |path: &str, body: &'static str, who: &str| {
            let res = app.handle(with(form(path, body), who));
            async { res.await.status() }
        };
        let add = "company=acme-1&name=+Wile+Coyote+&title=CTO&email=wile%40acme.com&phone=%2B1";
        assert_eq!(status("/contacts", add, &ana).await, StatusCode::SEE_OTHER);
        let added = contacts(ws).await.unwrap().remove(0);
        assert_eq!(
            (&added.name[..], &added.company.name[..], &added.email[..]),
            ("Wile Coyote", "Acme", "wile@acme.com")
        );

        let path = format!("/contacts/{}", added.id);
        let edit = "company=globex-2&name=Wile+E.&title=&email=&phone=";
        let demo = cookie(&app.handle(form("/demo", "")).await);
        for (path, body, who, expected) in [
            // Another Workspace's Company, then another Workspace's Contact.
            ("/contacts", add, &ben, StatusCode::NOT_FOUND),
            (
                &path[..],
                "company=initech-1&name=x&title=&email=&phone=",
                &ben,
                StatusCode::NOT_FOUND,
            ),
            (
                &path[..],
                "company=initech-1&name=x&title=&email=&phone=",
                &ana,
                StatusCode::NOT_FOUND,
            ),
            ("/contacts", add, &demo, StatusCode::FORBIDDEN),
            (&path[..], edit, &demo, StatusCode::FORBIDDEN),
            ("/contacts/x", edit, &ana, StatusCode::NOT_FOUND),
            (
                "/contacts",
                "company=acme-1&name=+&title=&email=&phone=",
                &ana,
                StatusCode::BAD_REQUEST,
            ),
            (
                "/contacts",
                "company=acme-1&name=x&title=&email=nope&phone=",
                &ana,
                StatusCode::BAD_REQUEST,
            ),
        ] {
            assert_eq!(status(path, body, who).await, expected, "{path} {body}");
        }
        assert_eq!(contacts(ws).await.unwrap()[0].name, "Wile Coyote");
        assert!(contacts(bens).await.unwrap().is_empty());

        assert_eq!(status(&path, edit, &ana).await, StatusCode::SEE_OTHER);
        let all = contacts(ws).await.unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(
            (
                &all[0].name[..],
                &all[0].company.name[..],
                &all[0].email[..]
            ),
            ("Wile E.", "Globex", "")
        );

        // The form opens with the Contact's values for a Member, never for the Demo User.
        let html = |path: String, who: String| {
            let res = app.handle(with(request("GET", &path), &who));
            async {
                let body = topcoat::router::to_bytes(res.await.into_body(), usize::MAX)
                    .await
                    .unwrap();
                String::from_utf8_lossy(&body).into_owned()
            }
        };
        let open = html(format!("/contacts?contact={}", added.id), ana).await;
        assert!(open.contains("Edit Contact") && open.contains("value=\"Wile E.\""));
        let shown = html("/contacts?contact=new".into(), demo).await;
        assert!(!shown.contains("contact-name") && !shown.contains("Add Contact"));
    }

    #[sqlx::test]
    async fn a_member_logs_an_activity_and_nobody_else_can(db: sqlx::PgPool) {
        use crate::features::{
            activities::{Kind, activities},
            companies::{Filters, NewCompany, add_company, companies, filter_companies},
        };
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let sign_up = |body: &'static str| app.handle(form("/sign-up", body));
        let ana = cookie(&sign_up("name=Ana&email=ana%40example.com&password=correct+horse").await);
        let ben =
            cookie(&sign_up("name=Ben&email=ben%40example.com&password=battery+staple").await);
        let (ws, bens) = (
            workspace_of("ana@example.com").await,
            workspace_of("ben@example.com").await,
        );
        // Ids acme-1 and Ben's initech-1; Acme was last heard from 75 days before "today".
        for (workspace, name) in [(ws, "Acme"), (bens, "Initech")] {
            let company = NewCompany {
                name: name.into(),
                interaction_date: "2026-07-01".into(),
                ..Default::default()
            };
            add_company(workspace, company).await.unwrap().unwrap();
        }
        let in_week = async || {
            let week = Filters {
                window: 7,
                ..Filters::default()
            };
            filter_companies(companies(ws).await.unwrap(), &week, &[]).len()
        };
        assert_eq!(in_week().await, 0);

        let status = |body: &str, who: &str| {
            let res = app.handle(with(form("/activities", body.to_owned()), who));
            async { res.await.status() }
        };
        let log = "company=acme-1&type=Call&label=Pricing&date=2026-09-10";
        let demo = cookie(&app.handle(form("/demo", "")).await);
        for (body, who, expected) in [
            // Another Workspace's Company.
            (log, &ben, StatusCode::NOT_FOUND),
            (log, &demo, StatusCode::FORBIDDEN),
            (&log.replace("Call", "Fax"), &ana, StatusCode::BAD_REQUEST),
            (
                &log.replace("Pricing", "Gossip"),
                &ana,
                StatusCode::BAD_REQUEST,
            ),
            // After "today", a day September doesn't have, and no date.
            (
                &log.replace("09-10", "09-15"),
                &ana,
                StatusCode::BAD_REQUEST,
            ),
            (
                &log.replace("09-10", "06-31"),
                &ana,
                StatusCode::BAD_REQUEST,
            ),
            (
                &log.replace("2026-09-10", ""),
                &ana,
                StatusCode::BAD_REQUEST,
            ),
        ] {
            assert_eq!(status(body, who).await, expected, "{body}");
        }
        assert!(activities(ws).await.unwrap().is_empty());
        assert!(activities(bens).await.unwrap().is_empty());

        // The second, logged later on the same date, is the newest; an older one changes nothing.
        for body in [
            log,
            &log.replace("Call", "Email").replace("Pricing", "Legal"),
            &log.replace("09-10", "08-01"),
        ] {
            assert_eq!(status(body, &ana).await, StatusCode::SEE_OTHER, "{body}");
        }
        let feed = activities(ws).await.unwrap();
        assert_eq!(
            feed.iter()
                .map(|a| (a.kind, a.label, a.days_ago))
                .collect::<Vec<_>>(),
            [
                (Kind::Email, "Legal", 4),
                (Kind::Call, "Pricing", 4),
                (Kind::Call, "Pricing", 44)
            ]
        );
        let acme = companies(ws).await.unwrap().remove(0);
        assert_eq!(
            (
                &acme.last_interaction.date[..],
                acme.last_interaction.label,
                acme.activity_days
            ),
            ("2026-09-10", "Legal", 4)
        );
        assert_eq!(in_week().await, 1);

        // The form opens for a Member, never for the Demo User.
        let html = |who: String| {
            let res = app.handle(with(request("GET", "/activities?activity=new"), &who));
            async {
                let body = topcoat::router::to_bytes(res.await.into_body(), usize::MAX)
                    .await
                    .unwrap();
                String::from_utf8_lossy(&body).into_owned()
            }
        };
        let open = html(ana).await;
        assert!(open.contains("?activity=new") && open.contains("activity-label"));
        assert!(open.contains("value=\"acme-1\""));
        let shown = html(demo).await;
        assert!(!shown.contains("activity-label") && !shown.contains("?activity=new"));
    }

    #[sqlx::test]
    async fn the_demo_user_cannot_edit_or_delete_a_company(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let app = routes(assets());
        let demo = cookie(&app.handle(form("/demo", "")).await);
        for path in ["/companies/apple", "/companies/apple/delete"] {
            let mut req = with(form(path, ""), &demo);
            req.headers_mut().insert(
                header::CONTENT_TYPE,
                "multipart/form-data; boundary=x".parse().unwrap(),
            );
            let res = app.handle(req).await;
            assert_eq!(res.status(), StatusCode::FORBIDDEN, "{path}");
        }
        let workspace = crate::features::db::demo_workspace().await.unwrap();
        let apple = crate::features::companies::company_by_id(workspace, "apple")
            .await
            .unwrap();
        assert!(apple.is_some());
    }

    #[sqlx::test]
    async fn sign_in_returns_to_the_asked_page_and_sign_out_ends_the_session(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        crate::features::users::sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let app = routes(assets());

        // A wrong password and an unknown email get the same answer: the form again.
        for body in [
            "email=ana%40example.com&password=wrong+horse",
            "email=nobody%40example.com&password=correct+horse",
        ] {
            let res = app.handle(form("/sign-in", body)).await;
            assert_eq!(res.status(), StatusCode::OK, "{body}");
            assert!(res.headers().get(header::SET_COOKIE).is_none(), "{body}");
        }

        // An off-site next is ignored.
        let res = app
            .handle(form(
                "/sign-in",
                "email=ana%40example.com&password=correct+horse&next=%2F%2Fevil.example",
            ))
            .await;
        assert_eq!(res.headers()[header::LOCATION], "/");

        let res = app
            .handle(form(
                "/sign-in",
                "email=ANA%40example.com&password=correct+horse&next=%2F%3Fcompany%3Dapple",
            ))
            .await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        assert_eq!(res.headers()[header::LOCATION], "/?company=apple");
        let session = cookie(&res);

        // A visit pushes a session that is about to expire a full 30 days out.
        sqlx::query("update sessions set expires_at = now() + interval '1 hour'")
            .execute(crate::features::db::pool())
            .await
            .unwrap();
        assert_eq!(
            app.handle(with(request("GET", "/?company=apple"), &session))
                .await
                .status(),
            StatusCode::OK
        );
        // Two sessions exist (the off-site sign-in made one); only the visiting one slides.
        let slid: i64 = sqlx::query_scalar(
            "select count(*) from sessions where expires_at > now() + interval '29 days'",
        )
        .fetch_one(crate::features::db::pool())
        .await
        .unwrap();
        assert_eq!(slid, 1);

        let res = app
            .handle(with(request("POST", "/sign-out"), &session))
            .await;
        assert_eq!(res.headers()[header::LOCATION], "/welcome");
        // The record is gone, so the old cookie no longer signs anyone in.
        let res = app.handle(with(request("GET", "/"), &session)).await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
        assert_eq!(res.headers()[header::LOCATION], "/welcome");
    }
}
