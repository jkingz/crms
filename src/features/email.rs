//! Email, sent through Resend's HTTP API.

use std::time::Duration;

use serde::Serialize;

#[derive(Serialize)]
struct Message<'a> {
    from: &'a str,
    to: [&'a str; 1],
    subject: &'a str,
    text: &'a str,
}

/// Sends one plain-text email. Without `RESEND_API_KEY` nothing is sent: a debug build prints
/// the email instead, so its links work locally, and a release build returns an error.
#[cfg(not(test))]
pub async fn send(to: String, subject: &'static str, text: String) -> topcoat::Result<()> {
    let Ok(key) = std::env::var("RESEND_API_KEY") else {
        if cfg!(debug_assertions) {
            println!("RESEND_API_KEY is not set; not sent to {to}: {subject}\n\n{text}\n");
            return Ok(());
        }
        return Err(std::io::Error::other("RESEND_API_KEY is not set").into());
    };
    // Resend's shared test sender reaches only the Resend account's own address.
    let from =
        std::env::var("EMAIL_FROM").unwrap_or_else(|_| "CRMS <onboarding@resend.dev>".to_owned());
    // ureq blocks; keep it off the async workers.
    tokio::task::spawn_blocking(move || {
        let message = Message {
            from: &from,
            to: [&to],
            subject,
            text: &text,
        };
        post("https://api.resend.com/emails", &key, &message)
    })
    .await??;
    Ok(())
}

/// What tests sent, as (to, text): no test sends real email.
#[cfg(test)]
pub static OUTBOX: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
pub async fn send(to: String, _subject: &'static str, text: String) -> topcoat::Result<()> {
    OUTBOX.lock().unwrap().push((to, text));
    Ok(())
}

/// Anything but a 2xx answer is an error.
fn post(endpoint: &str, key: &str, message: &Message) -> Result<(), ureq::Error> {
    ureq::post(endpoint)
        .config()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .header("Authorization", format!("Bearer {key}"))
        .send_json(message)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;

    /// Posts to a local server that answers `status`; returns the outcome and the raw request.
    fn post_to_local(status: &'static str) -> (Result<(), ureq::Error>, String) {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/emails", server.local_addr().unwrap());
        let seen = std::thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            let mut request = Vec::new();
            let mut buf = [0; 4096];
            while !request.ends_with(b"}") {
                let n = stream.read(&mut buf).unwrap();
                assert_ne!(n, 0, "the request ended before its body");
                request.extend_from_slice(&buf[..n]);
            }
            write!(stream, "HTTP/1.1 {status}\r\ncontent-length: 0\r\n\r\n").unwrap();
            String::from_utf8(request).unwrap()
        });
        let message = Message {
            from: "CRMS <a@example.com>",
            to: ["ana@example.com"],
            subject: "Hi",
            text: "Body",
        };
        let sent = post(&url, "re_test", &message);
        (sent, seen.join().unwrap())
    }

    #[test]
    fn posts_what_resend_expects_and_reports_a_refusal() {
        let (sent, request) = post_to_local("200 OK");
        sent.unwrap();
        let (head, body) = request.split_once("\r\n\r\n").unwrap();
        let head = head.to_lowercase();
        assert!(head.starts_with("post /emails "), "{head}");
        assert!(head.contains("authorization: bearer re_test"), "{head}");
        // Resend refuses requests without one.
        assert!(head.contains("user-agent: "), "{head}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(body).unwrap(),
            serde_json::json!({
                "from": "CRMS <a@example.com>",
                "to": ["ana@example.com"],
                "subject": "Hi",
                "text": "Body",
            })
        );

        let (refused, _) = post_to_local("403 Forbidden");
        assert!(matches!(refused, Err(ureq::Error::StatusCode(403))));
    }
}
