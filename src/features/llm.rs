//! The LLM that reads Inbound Calls, through an OpenAI-compatible chat completions endpoint:
//! Gemini by default, or any other provider by changing `LLM_BASE_URL` and `LLM_MODEL`.

/// Gemini's OpenAI-compatible endpoint.
#[cfg(not(test))]
const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta/openai";
#[cfg(not(test))]
const DEFAULT_MODEL: &str = "gemini-3.5-flash-lite";
#[cfg(not(test))]
const TIMEOUT_SECS: u64 = 30;

/// Sends `system` and `user` and asks for a JSON object; the reply's text. `Err` is a reason
/// fit for the Intake page.
#[cfg(not(test))]
pub async fn complete(system: String, user: String) -> Result<String, String> {
    let env = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let key = env("LLM_API_KEY").ok_or("LLM_API_KEY is not set.")?;
    let base = env("LLM_BASE_URL").unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
    let model = env("LLM_MODEL").unwrap_or_else(|| DEFAULT_MODEL.to_owned());
    // ureq blocks; keep it off the async workers.
    tokio::task::spawn_blocking(move || post(&base, &key, &model, &system, &user))
        .await
        .map_err(|e| format!("The LLM call stopped: {e}"))?
}

#[cfg(not(test))]
fn post(base: &str, key: &str, model: &str, system: &str, user: &str) -> Result<String, String> {
    #[derive(serde::Serialize)]
    struct Message<'a> {
        role: &'a str,
        content: &'a str,
    }
    #[derive(serde::Serialize)]
    struct Format {
        #[serde(rename = "type")]
        kind: &'static str,
    }
    #[derive(serde::Serialize)]
    struct Request<'a> {
        model: &'a str,
        messages: [Message<'a>; 2],
        response_format: Format,
    }
    #[derive(serde::Deserialize)]
    struct Reply {
        choices: Vec<Choice>,
    }
    #[derive(serde::Deserialize)]
    struct Choice {
        message: Content,
    }
    #[derive(serde::Deserialize)]
    struct Content {
        content: Option<String>,
    }

    let request = Request {
        model,
        messages: [
            Message {
                role: "system",
                content: system,
            },
            Message {
                role: "user",
                content: user,
            },
        ],
        response_format: Format {
            kind: "json_object",
        },
    };
    let mut res = ureq::post(format!("{}/chat/completions", base.trim_end_matches('/')))
        .config()
        .timeout_global(Some(std::time::Duration::from_secs(TIMEOUT_SECS)))
        .build()
        .header("Authorization", format!("Bearer {key}"))
        .send_json(&request)
        .map_err(|e| match e {
            ureq::Error::Timeout(_) => {
                format!("The LLM didn't answer within {TIMEOUT_SECS} seconds.")
            }
            ureq::Error::StatusCode(code) => format!("The LLM answered HTTP {code}."),
            e => format!("The LLM couldn't be reached: {e}"),
        })?;
    let reply: Reply = res
        .body_mut()
        .read_json()
        .map_err(|e| format!("The LLM's reply couldn't be read: {e}"))?;
    reply
        .choices
        .into_iter()
        .next()
        .and_then(|c| c.message.content)
        .ok_or_else(|| "The LLM sent an empty reply.".to_owned())
}

/// The replies tests queue for [`complete`], oldest first: no test calls a real LLM.
#[cfg(test)]
pub static REPLIES: std::sync::Mutex<Vec<Result<String, String>>> =
    std::sync::Mutex::new(Vec::new());

#[cfg(test)]
pub async fn complete(_system: String, _user: String) -> Result<String, String> {
    let mut replies = REPLIES.lock().unwrap();
    if replies.is_empty() {
        return Err("no reply queued".to_owned());
    }
    replies.remove(0)
}
