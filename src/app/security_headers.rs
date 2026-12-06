//! Security headers on every response, errors included.

use topcoat::{
    context::Cx,
    router::{Body, LayerFn, LayerFuture, Next, header::HeaderValue, response::response_headers},
};

/// `script-src` allows inline handlers and the browser runtime, which compiles its
/// expressions with `new Function`; framing, plugins, `<base>` and foreign form targets
/// are what this policy shuts off.
/// shortcut: 'unsafe-inline' and 'unsafe-eval' in script-src; drop them once inline handlers move to assets/*.ts and Topcoat stops using new Function.
const CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

const HEADERS: [(&str, &str); 5] = [
    ("content-security-policy", CSP),
    ("strict-transport-security", "max-age=31536000"),
    ("x-content-type-options", "nosniff"),
    ("x-frame-options", "DENY"),
    ("referrer-policy", "strict-origin-when-cross-origin"),
];

/// Wraps every request, including ones that match no route.
pub fn layer() -> LayerFn {
    LayerFn::new(None::<&str>, handle)
}

fn handle<'a>(cx: &'a Cx, body: Body, next: Next<'a>) -> LayerFuture<'a> {
    Box::pin(async move {
        match next.run(cx, body).await {
            // A route that sets its own header (the logo's sandbox CSP) keeps it.
            Ok(mut res) => {
                for (name, value) in HEADERS {
                    res.headers_mut()
                        .entry(name)
                        .or_insert(HeaderValue::from_static(value));
                }
                Ok(res)
            }
            // Error responses are built after the chain, from the queued headers.
            Err(e) => {
                for (name, value) in HEADERS {
                    response_headers(cx).append(
                        topcoat::router::header::HeaderName::from_static(name),
                        HeaderValue::from_static(value),
                    );
                }
                Err(e)
            }
        }
    })
}
