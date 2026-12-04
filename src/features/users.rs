//! Users: signing up and the sessions that keep a browser signed in (ADR 0003). Passwords are
//! stored as Argon2id hashes; sessions as the hash of their token, never the token itself.

use std::time::{SystemTime, UNIX_EPOCH};

use argon2::{Argon2, password_hash::PasswordHasher};

use crate::features::db::pool;

/// Checks the sign-up form and creates the User. The inner `Err` is a message for the form
/// (bad input, or the email already has a User); the outer one is a database or hashing failure.
pub async fn sign_up(
    name: &str,
    email: &str,
    password: &str,
) -> topcoat::Result<Result<i64, &'static str>> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Ok(Err("Enter your name, up to 80 characters."));
    }
    let email = email.trim().to_lowercase();
    if !valid_email(&email) {
        return Ok(Err("Enter a valid email address."));
    }
    if password.chars().count() < 8 {
        return Ok(Err("Use at least 8 characters for your password."));
    }
    // Argon2 works on the whole input; a bound keeps one request from costing much more.
    if password.len() > 1024 {
        return Ok(Err("Keep your password under 1,024 characters."));
    }
    let password = password.to_owned();
    // Hashing takes tens of milliseconds of CPU; keep it off the async workers.
    let hash = tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|h| h.to_string())
    })
    .await?
    .map_err(|e| std::io::Error::other(e.to_string()))?;
    let id: Option<i64> = sqlx::query_scalar(
        "insert into users (name, email, password_hash) values ($1, $2, $3)
         on conflict (email) do nothing returning id",
    )
    .bind(name)
    .bind(&email)
    .bind(hash)
    .fetch_optional(pool())
    .await?;
    Ok(id.ok_or("A User with this email already exists."))
}

/// Records a session started with `topcoat::session::start`.
pub async fn start_session(
    user_id: i64,
    token_hash: &[u8],
    expires_at: SystemTime,
) -> sqlx::Result<()> {
    let expires = expires_at
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    sqlx::query(
        "insert into sessions (token_hash, user_id, expires_at) values ($1, $2, to_timestamp($3))",
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(expires)
    .execute(pool())
    .await?;
    Ok(())
}

/// The name of the User a session token hash belongs to, while the session is unexpired.
pub async fn session_user(token_hash: &[u8]) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar(
        "select u.name from sessions s join users u on u.id = s.user_id
         where s.token_hash = $1 and s.expires_at > now()",
    )
    .bind(token_hash)
    .fetch_optional(pool())
    .await
}

// shortcut: a shape check, not delivery; confirm addresses by email when sign-in needs it.
fn valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    email.len() <= 254
        && !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[sqlx::test]
    async fn signs_up_hashes_and_refuses_a_taken_email(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        assert!(sign_up(" ", "a@b.co", "longenough").await.unwrap().is_err());
        assert!(
            sign_up("Ana", "not-an-email", "longenough")
                .await
                .unwrap()
                .is_err()
        );
        assert!(
            sign_up("Ana", "ana@example.com", "short")
                .await
                .unwrap()
                .is_err()
        );

        let id = sign_up(" Ana Cruz ", " Ana@Example.com ", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let (name, email, hash): (String, String, String) =
            sqlx::query_as("select name, email, password_hash from users where id = $1")
                .bind(id)
                .fetch_one(pool())
                .await
                .unwrap();
        assert_eq!(
            (name.as_str(), email.as_str()),
            ("Ana Cruz", "ana@example.com")
        );
        assert!(hash.starts_with("$argon2id$") && !hash.contains("correct horse"));

        // The same email in another case is the same User.
        assert_eq!(
            sign_up("Ana", "ANA@example.com", "another one")
                .await
                .unwrap(),
            Err("A User with this email already exists.")
        );
    }

    #[sqlx::test]
    async fn sessions_resolve_until_they_expire(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let id = sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let live = [1u8; 32];
        let old = [2u8; 32];
        let day = std::time::Duration::from_secs(86_400);
        start_session(id, &live, SystemTime::now() + day)
            .await
            .unwrap();
        start_session(id, &old, SystemTime::now() - day)
            .await
            .unwrap();
        assert_eq!(session_user(&live).await.unwrap(), Some("Ana".into()));
        assert!(session_user(&old).await.unwrap().is_none());
        assert!(session_user(&[3u8; 32]).await.unwrap().is_none());
    }
}
