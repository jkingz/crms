//! One-line posts to a Slack or Discord channel, through the incoming webhook in
//! `CHAT_WEBHOOK_URL`.

/// Posts `text`; without `CHAT_WEBHOOK_URL` nothing is sent. `Err` is a reason fit for the log: it
/// never holds the URL, which is a secret.
pub async fn post(text: String) -> Result<(), String> {
    let url = std::env::var("CHAT_WEBHOOK_URL").unwrap_or_default();
    // Tests post to their own local server only, whatever the shell has set.
    if url.is_empty() || (cfg!(test) && !url.starts_with("http://127.0.0.1:")) {
        return Ok(());
    }
    // ureq blocks; keep it off the async workers.
    tokio::task::spawn_blocking(move || {
        ureq::post(&url)
            .config()
            .timeout_global(Some(std::time::Duration::from_secs(10)))
            .build()
            .send_json(payload(&url, &text))
            .map(drop)
            .map_err(|e| match e {
                ureq::Error::StatusCode(code) => format!("the chat webhook answered HTTP {code}"),
                ureq::Error::BadUri(_) => "CHAT_WEBHOOK_URL is not a URL".to_owned(),
                e => format!("the chat webhook couldn't be reached: {e}"),
            })
    })
    .await
    .map_err(|e| format!("the chat post stopped: {e}"))?
}

/// Discord reads `content`, Slack `text`. The text holds what a caller said, so neither may read a
/// mention such as `@everyone` or `<!channel>` in it.
fn payload(url: &str, text: &str) -> serde_json::Value {
    if url.contains("discord") {
        serde_json::json!({ "content": text, "allowed_mentions": { "parse": [] } })
    } else {
        let text = text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        serde_json::json!({ "text": text })
    }
}

/// Answers `status` to one post on a local port: the URL to set, and the body it got.
#[cfg(test)]
pub fn local_webhook(status: &'static str) -> (String, std::thread::JoinHandle<serde_json::Value>) {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/hook", server.local_addr().unwrap());
    let seen = std::thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        let mut request = Vec::new();
        let mut buf = [0; 4096];
        loop {
            let n = stream.read(&mut buf).unwrap();
            assert_ne!(n, 0, "the request ended before its body");
            request.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&request);
            let body = text.split_once("\r\n\r\n").map_or("", |(_, b)| b);
            if let Ok(json) = serde_json::from_str(body) {
                write!(stream, "HTTP/1.1 {status}\r\ncontent-length: 0\r\n\r\n").unwrap();
                return json;
            }
        }
    });
    (url, seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slack_and_discord_each_get_their_shape_and_no_mentions() {
        assert_eq!(
            payload("https://hooks.slack.com/services/T/B/x", "<!channel> R&D"),
            serde_json::json!({ "text": "&lt;!channel&gt; R&amp;D" })
        );
        assert_eq!(
            payload("https://discord.com/api/webhooks/1/x", "@everyone R&D"),
            serde_json::json!({ "content": "@everyone R&D", "allowed_mentions": { "parse": [] } })
        );
    }
}
