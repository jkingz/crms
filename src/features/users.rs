//! Users: signing up and the sessions that keep a browser signed in (ADR 0003). Passwords are
//! stored as Argon2id hashes; sessions as the hash of their token, never the token itself.

use std::time::{SystemTime, UNIX_EPOCH};

use std::sync::LazyLock;

use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use topcoat::session::Token;

use crate::features::db::{WorkspaceId, pool};

/// Checks the sign-up form and creates the User, with a Workspace of their own as its Admin
/// (ADR 0005). The inner `Err` is a message for the form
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
    if email == DEMO_EMAIL {
        return Ok(Err("A User with this email already exists."));
    }
    let hash = match hash_password(password).await? {
        Ok(hash) => hash,
        Err(message) => return Ok(Err(message)),
    };
    let mut tx = pool().begin().await?;
    let id: Option<i64> = sqlx::query_scalar(
        "insert into users (name, email, password_hash) values ($1, $2, $3)
         on conflict (email) do nothing returning id",
    )
    .bind(name)
    .bind(&email)
    .bind(hash)
    .fetch_optional(&mut *tx)
    .await?;
    let Some(id) = id else {
        return Ok(Err("A User with this email already exists."));
    };
    sqlx::query(
        "with w as (insert into workspaces (name) values ($2 || '''s Workspace') returning id)
         insert into memberships (workspace_id, user_id, role) select id, $1, 'admin' from w",
    )
    .bind(id)
    .bind(name)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(Ok(id))
}

/// The Argon2id hash of a new password; the inner `Err` is a message for the form.
async fn hash_password(password: &str) -> topcoat::Result<Result<String, &'static str>> {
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
    Ok(Ok(hash))
}

/// Checks an email and password; the User's id when they match. A wrong email still costs one
/// hash check, so timing doesn't tell which emails have Users.
pub async fn sign_in(email: &str, password: &str) -> topcoat::Result<Option<i64>> {
    /// A hash of a random password, checked when the email has no User.
    #[expect(
        clippy::expect_used,
        reason = "hashing a fresh random password with default parameters cannot fail"
    )]
    static NO_USER: LazyLock<String> = LazyLock::new(|| {
        let random = Token::random().encode();
        Argon2::default()
            .hash_password(random.as_bytes())
            .expect("hashing a random password")
            .to_string()
    });
    if password.len() > 1024 {
        return Ok(None);
    }
    let row: Option<(i64, String)> =
        sqlx::query_as("select id, password_hash from users where email = $1")
            .bind(email.trim().to_lowercase())
            .fetch_optional(pool())
            .await?;
    let (id, hash) = match row {
        Some((id, hash)) => (Some(id), hash),
        None => (None, NO_USER.clone()),
    };
    let password = password.to_owned();
    let matches = tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).is_ok_and(|hash| {
            Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_ok()
        })
    })
    .await?;
    Ok(id.filter(|_| matches))
}

/// How long a session lasts from sign-in, however often it is used. Within it, a session also
/// ends once idle for its sliding lifetime.
pub const MAX_SESSION_DAYS: i32 = 30;

/// Records a session started with `topcoat::session::start`, looking at the User's first
/// Workspace, and deletes the sessions that have ended, so the table holds only live ones.
pub async fn start_session(
    user_id: i64,
    token_hash: &[u8],
    expires_at: SystemTime,
) -> sqlx::Result<()> {
    delete_ended_sessions().await?;
    sqlx::query(
        "insert into sessions (token_hash, user_id, expires_at, workspace_id)
         values ($1, $2, to_timestamp($3),
                 (select workspace_id from memberships where user_id = $2
                  order by created_at, workspace_id limit 1))",
    )
    .bind(token_hash)
    .bind(user_id)
    .bind(seconds(expires_at))
    .execute(pool())
    .await?;
    Ok(())
}

/// Deletes sessions that are idle past their expiry or older than [`MAX_SESSION_DAYS`].
pub async fn delete_ended_sessions() -> sqlx::Result<u64> {
    let done = sqlx::query(
        "delete from sessions
         where expires_at <= now() or created_at <= now() - make_interval(days => $1)",
    )
    .bind(MAX_SESSION_DAYS)
    .execute(pool())
    .await?;
    Ok(done.rows_affected())
}

/// Moves a session's expiry, for sliding expiration.
pub async fn extend_session(token_hash: &[u8], expires_at: SystemTime) -> sqlx::Result<()> {
    sqlx::query("update sessions set expires_at = to_timestamp($2) where token_hash = $1")
        .bind(token_hash)
        .bind(seconds(expires_at))
        .execute(pool())
        .await?;
    Ok(())
}

/// Deletes a session, so its token no longer signs anyone in.
pub async fn end_session(token_hash: &[u8]) -> sqlx::Result<()> {
    sqlx::query("delete from sessions where token_hash = $1")
        .bind(token_hash)
        .execute(pool())
        .await?;
    Ok(())
}

fn seconds(at: SystemTime) -> f64 {
    at.duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

/// The Demo User's email: a reserved `.invalid` address, never a real inbox.
pub const DEMO_EMAIL: &str = "demo@crms.invalid";

/// The Demo User's id, created on first use as a Member of the Demo Workspace. The stored hash
/// is not a hash, so no password signs in as them.
pub async fn demo_user() -> sqlx::Result<i64> {
    sqlx::query_scalar(
        "with u as (
             insert into users (name, email, password_hash) values ('Demo User', $1, '!')
             on conflict (email) do update set password_hash = excluded.password_hash
             returning id
         ), m as (
             insert into memberships (workspace_id, user_id, role, title)
             select w.id, u.id, 'member', 'Head of Sales' from workspaces w, u where w.demo
             on conflict (workspace_id, user_id) do update set title = excluded.title
         )
         select id from u",
    )
    .bind(DEMO_EMAIL)
    .fetch_one(pool())
    .await
}

/// A signed-in User: the Current User of their own requests.
#[derive(Clone)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    /// What their own profile shows: their title in that Workspace, else their role.
    pub title: String,
    /// The Workspace this session is looking at; the User is a Member of it.
    pub workspace: WorkspaceId,
    /// Whether they opened a link sent to their email.
    pub verified: bool,
    /// Whether they are an Admin of [`Self::workspace`].
    pub admin: bool,
}

impl User {
    /// The read-only Demo User: may look at everything but change nothing.
    pub fn is_demo(&self) -> bool {
        self.email == DEMO_EMAIL
    }

    /// Shown where an Owner has an avatar.
    pub fn initial(&self) -> String {
        self.name
            .chars()
            .next()
            .unwrap_or_default()
            .to_uppercase()
            .to_string()
    }
}

/// The User a session token hash belongs to, while the session is neither idle past its expiry
/// nor older than [`MAX_SESSION_DAYS`], and the User is still a Member of its Workspace.
pub async fn session_user(token_hash: &[u8]) -> sqlx::Result<Option<User>> {
    let row: Option<(i64, String, String, String, i64, bool, bool)> = sqlx::query_as(
        "select u.id, u.name, u.email, coalesce(m.title, initcap(m.role)), s.workspace_id,
                u.email_verified_at is not null, m.role = 'admin'
         from sessions s
         join users u on u.id = s.user_id
         join memberships m on m.workspace_id = s.workspace_id and m.user_id = s.user_id
         where s.token_hash = $1 and s.expires_at > now()
           and s.created_at > now() - make_interval(days => $2)",
    )
    .bind(token_hash)
    .bind(MAX_SESSION_DAYS)
    .fetch_optional(pool())
    .await?;
    Ok(row.map(
        |(id, name, email, title, workspace, verified, admin)| User {
            id,
            name,
            email,
            title,
            workspace: WorkspaceId(workspace),
            verified,
            admin,
        },
    ))
}

/// Stores a new verify link for the User, good for 24 hours; their email and the link's token.
/// Deletes expired links, so the table holds only live ones.
pub async fn new_verification(user_id: i64) -> sqlx::Result<(String, String)> {
    sqlx::query("delete from email_verifications where expires_at <= now()")
        .execute(pool())
        .await?;
    let token = Token::random();
    let email = sqlx::query_scalar(
        "insert into email_verifications (token_hash, user_id, expires_at)
         values ($1, $2, now() + interval '24 hours')
         returning (select email from users where id = $2)",
    )
    .bind(&token.hash()[..])
    .bind(user_id)
    .fetch_one(pool())
    .await?;
    Ok((email, token.encode()))
}

/// Verifies the email of the User a live link was sent to, and deletes all their links, so each
/// works once. False when the token is malformed, expired or used.
pub async fn verify_email(token: &str) -> sqlx::Result<bool> {
    let Ok(token) = Token::decode(token) else {
        return Ok(false);
    };
    let done = sqlx::query(
        "with link as (
             select user_id from email_verifications where token_hash = $1 and expires_at > now()
         ), used as (
             delete from email_verifications v using link where v.user_id = link.user_id
         )
         update users u set email_verified_at = now() from link where u.id = link.user_id",
    )
    .bind(&token.hash()[..])
    .execute(pool())
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Stores a new reset link for the User with this email, good for an hour; their email and the
/// link's token. None when there is no such User, or it is the Demo User, who has no password.
/// Deletes expired links, so the table holds only live ones.
pub async fn new_password_reset(email: &str) -> sqlx::Result<Option<(String, String)>> {
    sqlx::query("delete from password_resets where expires_at <= now()")
        .execute(pool())
        .await?;
    let token = Token::random();
    let email = email.trim().to_lowercase();
    let done = sqlx::query(
        "insert into password_resets (token_hash, user_id, expires_at)
         select $1, id, now() + interval '1 hour' from users where email = $2 and email <> $3",
    )
    .bind(&token.hash()[..])
    .bind(&email)
    .bind(DEMO_EMAIL)
    .execute(pool())
    .await?;
    Ok((done.rows_affected() > 0).then(|| (email, token.encode())))
}

/// Sets the password of the User a live reset link was sent to, deletes all their reset links, so
/// each works once, and ends all their sessions; the User's id. The inner `Err` is a message for
/// the form; a refused password leaves the link usable.
pub async fn reset_password(
    token: &str,
    password: &str,
) -> topcoat::Result<Result<i64, &'static str>> {
    const DEAD: &str = "This link has expired or was already used.";
    let Ok(token) = Token::decode(token) else {
        return Ok(Err(DEAD));
    };
    let hash = token.hash();
    // Checked before hashing the password, so a made-up link costs no CPU.
    let live: bool = sqlx::query_scalar(
        "select exists (select from password_resets where token_hash = $1 and expires_at > now())",
    )
    .bind(&hash[..])
    .fetch_one(pool())
    .await?;
    if !live {
        return Ok(Err(DEAD));
    }
    let password_hash = match hash_password(password).await? {
        Ok(hash) => hash,
        Err(message) => return Ok(Err(message)),
    };
    let mut tx = pool().begin().await?;
    // Of two requests with one link, the second waits here and then finds it gone.
    let id: Option<i64> = sqlx::query_scalar(
        "delete from password_resets where token_hash = $1 and expires_at > now()
         returning user_id",
    )
    .bind(&hash[..])
    .fetch_optional(&mut *tx)
    .await?;
    let Some(id) = id else {
        return Ok(Err(DEAD));
    };
    sqlx::query("update users set password_hash = $2 where id = $1")
        .bind(id)
        .bind(password_hash)
        .execute(&mut *tx)
        .await?;
    for sql in [
        "delete from password_resets where user_id = $1",
        "delete from sessions where user_id = $1",
    ] {
        sqlx::query(sql).bind(id).execute(&mut *tx).await?;
    }
    tx.commit().await?;
    Ok(Ok(id))
}

/// A shape check, not delivery: the verify link proves the address.
pub(super) fn valid_email(email: &str) -> bool {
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
        let ana = session_user(&live).await.unwrap().unwrap();
        assert_eq!(
            (&ana.name[..], &ana.email[..], &ana.initial()[..]),
            ("Ana", "ana@example.com", "A")
        );
        assert!(session_user(&old).await.unwrap().is_none());
        assert!(session_user(&[3u8; 32]).await.unwrap().is_none());

        // Extending revives the old one; ending removes the live one.
        extend_session(&old, SystemTime::now() + day).await.unwrap();
        assert!(session_user(&old).await.unwrap().is_some());
        end_session(&live).await.unwrap();
        assert!(session_user(&live).await.unwrap().is_none());
    }

    #[sqlx::test]
    async fn sessions_end_at_the_absolute_lifetime_and_ended_rows_are_deleted(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let id = sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let day = std::time::Duration::from_secs(86_400);
        let (old, idle, live) = ([4u8; 32], [5u8; 32], [6u8; 32]);
        for hash in [old, idle] {
            start_session(id, &hash, SystemTime::now() + day)
                .await
                .unwrap();
        }
        // Started 31 days ago and used recently: past the absolute lifetime.
        sqlx::query(
            "update sessions set created_at = now() - interval '31 days' where token_hash = $1",
        )
        .bind(&old[..])
        .execute(pool())
        .await
        .unwrap();
        assert!(session_user(&old).await.unwrap().is_none());
        extend_session(&old, SystemTime::now() + day).await.unwrap();
        assert!(session_user(&old).await.unwrap().is_none());
        // Idle past its expiry.
        extend_session(&idle, SystemTime::now() - day)
            .await
            .unwrap();

        // The next sign-in deletes both, and keeps itself.
        start_session(id, &live, SystemTime::now() + day)
            .await
            .unwrap();
        let left: Vec<Vec<u8>> = sqlx::query_scalar("select token_hash from sessions")
            .fetch_all(pool())
            .await
            .unwrap();
        assert_eq!(left, vec![live.to_vec()]);
        assert!(session_user(&live).await.unwrap().is_some());
    }

    #[sqlx::test]
    async fn sign_up_makes_an_admin_and_sessions_look_at_their_workspace(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let (workspace, name, role): (i64, String, String) = sqlx::query_as(
            "select w.id, w.name, m.role from memberships m join workspaces w on w.id = m.workspace_id
             where m.user_id = $1 and not w.demo",
        )
        .bind(ana)
        .fetch_one(pool())
        .await
        .unwrap();
        assert_eq!((name.as_str(), role.as_str()), ("Ana's Workspace", "admin"));
        let day = std::time::Duration::from_secs(86_400);
        start_session(ana, &[7u8; 32], SystemTime::now() + day)
            .await
            .unwrap();
        let user = session_user(&[7u8; 32]).await.unwrap().unwrap();
        assert_eq!(user.workspace, WorkspaceId(workspace));

        // The Demo User is a Member of the Demo Workspace, however often they're fetched.
        let demo = demo_user().await.unwrap();
        assert_eq!(demo_user().await.unwrap(), demo);
        start_session(demo, &[8u8; 32], SystemTime::now() + day)
            .await
            .unwrap();
        let (demo_workspace, role): (i64, String) = sqlx::query_as(
            "select w.id, m.role from memberships m join workspaces w on w.id = m.workspace_id
             where m.user_id = $1 and w.demo",
        )
        .bind(demo)
        .fetch_one(pool())
        .await
        .unwrap();
        assert_eq!(role, "member");
        let user = session_user(&[8u8; 32]).await.unwrap().unwrap();
        assert_eq!(user.workspace, WorkspaceId(demo_workspace));

        // Leaving the Workspace ends what the session can see.
        sqlx::query("delete from memberships where user_id = $1")
            .bind(ana)
            .execute(pool())
            .await
            .unwrap();
        assert!(session_user(&[7u8; 32]).await.unwrap().is_none());
    }

    #[sqlx::test]
    async fn signs_in_with_the_right_password_only(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let id = sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            sign_in(" ANA@example.com ", "correct horse").await.unwrap(),
            Some(id)
        );
        assert_eq!(
            sign_in("ana@example.com", "wrong horse").await.unwrap(),
            None
        );
        assert_eq!(
            sign_in("nobody@example.com", "correct horse")
                .await
                .unwrap(),
            None
        );
    }
}
