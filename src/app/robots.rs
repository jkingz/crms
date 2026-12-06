//! `/robots.txt`: crawlers may read the landing page and nothing behind sign-in.

use topcoat::{Result, context::Cx, router::route};

#[route(GET "/robots.txt")]
async fn robots(cx: &Cx) -> Result<([(&'static str, &'static str); 1], &'static str)> {
    Ok((
        [("content-type", "text/plain; charset=utf-8")],
        "User-agent: *\nAllow: /welcome\nDisallow: /\n",
    ))
}
