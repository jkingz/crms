//! Application features. Each module holds everything one feature owns, such as its
//! data and business rules, for the pages in `app` to use.

pub mod activities;
pub mod chat;
pub mod companies;
pub mod contacts;
pub mod db;
pub mod deals;
pub mod email;
pub mod intake;
pub mod llm;
pub mod members;
pub mod notifications;
pub mod users;

/// Where the app is publicly reachable, for absolute URLs in link previews, emails and chat posts:
/// `PUBLIC_URL`, else the URL Render gives the service (unset on Vercel), else the local server.
pub fn public_url() -> String {
    std::env::var("PUBLIC_URL")
        .or_else(|_| std::env::var("RENDER_EXTERNAL_URL"))
        .unwrap_or_else(|_| "http://localhost:3000".to_owned())
}
