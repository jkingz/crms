//! Members of a Workspace, and the invites that bring new ones in (#128).

use topcoat::session::Token;

use crate::features::{
    db::{WorkspaceId, in_workspace, pool},
    users::valid_email,
};

/// One row of the Members page.
#[derive(sqlx::FromRow)]
pub struct Member {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub admin: bool,
}

/// The Workspace's Members, Admins first, then by name.
pub async fn members(workspace: WorkspaceId) -> sqlx::Result<Vec<Member>> {
    in_workspace(
        "select u.id, u.name, u.email, m.role = 'admin' as admin
         from memberships m join users u on u.id = m.user_id
         where m.workspace_id = $1
         order by m.role = 'admin' desc, lower(u.name), u.id",
        workspace,
    )
    .fetch_all(pool())
    .await
}

/// Stores a new invite into the Workspace, good for 7 days; the address to email it to and the
/// link's token. The inner `Err` is a message for the form. Deletes expired invites, so the table
/// holds only live ones.
pub async fn new_invite(
    workspace: WorkspaceId,
    email: &str,
) -> sqlx::Result<Result<(String, String), &'static str>> {
    let email = email.trim().to_lowercase();
    if !valid_email(&email) {
        return Ok(Err("Enter a valid email address."));
    }
    sqlx::query("delete from invites where expires_at <= now()")
        .execute(pool())
        .await?;
    let token = Token::random();
    sqlx::query(
        "insert into invites (token_hash, workspace_id, expires_at)
         values ($1, $2, now() + interval '7 days')",
    )
    .bind(&token.hash()[..])
    .bind(workspace.0)
    .execute(pool())
    .await?;
    Ok(Ok((email, token.encode())))
}

/// The name of the Workspace a live invite is for; None when the token is malformed, expired
/// or used.
pub async fn invited_to(token: &str) -> sqlx::Result<Option<String>> {
    let Ok(token) = Token::decode(token) else {
        return Ok(None);
    };
    sqlx::query_scalar(
        "select w.name from invites i join workspaces w on w.id = i.workspace_id
         where i.token_hash = $1 and i.expires_at > now()",
    )
    .bind(&token.hash()[..])
    .fetch_optional(pool())
    .await
}

/// Uses up a live invite: the User joins its Workspace as a Member (an existing Membership keeps
/// its role) and the session `session_hash` looks at it from now on. None when the token is
/// malformed, expired or used.
pub async fn accept_invite(
    token: &str,
    user_id: i64,
    session_hash: &[u8],
) -> sqlx::Result<Option<WorkspaceId>> {
    let Ok(token) = Token::decode(token) else {
        return Ok(None);
    };
    let mut tx = pool().begin().await?;
    // Of two requests with one link, the second waits here and then finds it gone.
    let workspace: Option<i64> = sqlx::query_scalar(
        "delete from invites where token_hash = $1 and expires_at > now() returning workspace_id",
    )
    .bind(&token.hash()[..])
    .fetch_optional(&mut *tx)
    .await?;
    let Some(workspace) = workspace else {
        return Ok(None);
    };
    sqlx::query(
        "insert into memberships (workspace_id, user_id, role) values ($1, $2, 'member')
         on conflict (workspace_id, user_id) do nothing",
    )
    .bind(workspace)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("update sessions set workspace_id = $2 where token_hash = $1 and user_id = $3")
        .bind(session_hash)
        .bind(workspace)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(Some(WorkspaceId(workspace)))
}

/// The Workspaces the session's User belongs to, by name: (id, name, whether the session is
/// looking at it).
pub async fn workspaces(session_hash: &[u8]) -> sqlx::Result<Vec<(i64, String, bool)>> {
    sqlx::query_as(
        "select w.id, w.name, w.id = s.workspace_id
         from sessions s
         join memberships m on m.user_id = s.user_id
         join workspaces w on w.id = m.workspace_id
         where s.token_hash = $1
         order by lower(w.name), w.id",
    )
    .bind(session_hash)
    .fetch_all(pool())
    .await
}

/// Points the session at another Workspace; false, changing nothing, when its User isn't a
/// Member of it.
pub async fn switch_workspace(session_hash: &[u8], workspace: i64) -> sqlx::Result<bool> {
    let done = sqlx::query(
        "update sessions s set workspace_id = $2 where token_hash = $1
         and exists (select from memberships m where m.workspace_id = $2 and m.user_id = s.user_id)",
    )
    .bind(session_hash)
    .bind(workspace)
    .execute(pool())
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Why [`remove_member`] removed no one.
#[derive(Debug, PartialEq, Eq)]
pub enum Refused {
    Yourself,
    /// The Member, or the Admin's own Admin role, is no longer in the Workspace.
    Gone,
}

/// An Admin removes a Member: the Member's Companies and Deals pass to the Admin, and their
/// sessions in the Workspace end.
pub async fn remove_member(
    workspace: WorkspaceId,
    admin: i64,
    member: i64,
) -> sqlx::Result<Result<(), Refused>> {
    // Only another Admin removes an Admin, so the last Admin can never be removed.
    if admin == member {
        return Ok(Err(Refused::Yourself));
    }
    let mut tx = pool().begin().await?;
    // Locks the Workspace's Memberships, so two Admins removing each other can't leave none.
    let rows: Vec<(i64, String, bool)> = in_workspace(
        "select u.id, u.name, m.role = 'admin' from memberships m join users u on u.id = m.user_id
         where m.workspace_id = $1 for update of m",
        workspace,
    )
    .fetch_all(&mut *tx)
    .await?;
    let find = |id| rows.iter().find(|(user, _, _)| *user == id);
    let (Some((_, admin_name, true)), Some((_, member_name, _))) = (find(admin), find(member))
    else {
        return Ok(Err(Refused::Gone));
    };
    // shortcut: Owners are matched by name, so a Member who shares the removed Member's name keeps
    // nothing apart; upgrade when Companies store an Owner's user id.
    for sql in [
        "update companies set owner = $3 where workspace_id = $1 and owner = $2",
        "update deals set owner = $3 where workspace_id = $1 and owner = $2",
    ] {
        sqlx::query(sql)
            .bind(workspace.0)
            .bind(member_name)
            .bind(admin_name)
            .execute(&mut *tx)
            .await?;
    }
    for sql in [
        "delete from memberships where workspace_id = $1 and user_id = $2",
        "delete from sessions where workspace_id = $1 and user_id = $2",
    ] {
        sqlx::query(sql)
            .bind(workspace.0)
            .bind(member)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Ok(()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::users::{session_user, sign_up, start_session};

    #[sqlx::test]
    async fn an_invite_works_once_within_7_days_and_joins_as_a_member(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ben = sign_up("Ben", "ben@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let day = std::time::Duration::from_secs(86_400);
        let (ana_session, ben_session) = ([1u8; 32], [2u8; 32]);
        start_session(ana, &ana_session, std::time::SystemTime::now() + day)
            .await
            .unwrap();
        start_session(ben, &ben_session, std::time::SystemTime::now() + day)
            .await
            .unwrap();
        let workspace = session_user(&ana_session).await.unwrap().unwrap().workspace;

        assert_eq!(
            new_invite(workspace, "not-an-email").await.unwrap(),
            Err("Enter a valid email address.")
        );
        let (to, token) = new_invite(workspace, " Ben@Example.com ")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(to, "ben@example.com");
        // Only the hash is stored.
        let stored: Vec<Vec<u8>> = sqlx::query_scalar("select token_hash from invites")
            .fetch_all(pool())
            .await
            .unwrap();
        assert_eq!(stored.len(), 1);
        assert_ne!(stored[0], token.as_bytes());
        assert_eq!(
            invited_to(&token).await.unwrap().as_deref(),
            Some("Ana's Workspace")
        );
        assert_eq!(invited_to("nonsense").await.unwrap(), None);

        // Used once: Ben joins as a Member and his session looks at Ana's Workspace.
        assert_eq!(
            accept_invite(&token, ben, &ben_session).await.unwrap(),
            Some(workspace)
        );
        let seen = session_user(&ben_session).await.unwrap().unwrap();
        assert_eq!(seen.workspace, workspace);
        assert!(!seen.admin);
        assert_eq!(
            accept_invite(&token, ben, &ben_session).await.unwrap(),
            None
        );
        assert_eq!(invited_to(&token).await.unwrap(), None);
        let list = members(workspace).await.unwrap();
        let rows: Vec<_> = list.iter().map(|m| (m.name.as_str(), m.admin)).collect();
        assert_eq!(rows, [("Ana", true), ("Ben", false)]);

        // An expired invite is refused, and an Admin who accepts one keeps their role.
        let (_, late) = new_invite(workspace, "ana@example.com")
            .await
            .unwrap()
            .unwrap();
        sqlx::query("update invites set expires_at = now()")
            .execute(pool())
            .await
            .unwrap();
        assert_eq!(invited_to(&late).await.unwrap(), None);
        assert_eq!(accept_invite(&late, ana, &ana_session).await.unwrap(), None);
        let (_, again) = new_invite(workspace, "ana@example.com")
            .await
            .unwrap()
            .unwrap();
        accept_invite(&again, ana, &ana_session).await.unwrap();
        assert!(session_user(&ana_session).await.unwrap().unwrap().admin);
    }

    #[sqlx::test]
    async fn a_user_switches_only_to_workspaces_they_belong_to(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ben = sign_up("Ben", "ben@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(86_400);
        let (ana_session, ben_session) = ([1u8; 32], [2u8; 32]);
        start_session(ana, &ana_session, later).await.unwrap();
        start_session(ben, &ben_session, later).await.unwrap();
        let anas = session_user(&ana_session).await.unwrap().unwrap().workspace;
        let bens = session_user(&ben_session).await.unwrap().unwrap().workspace;

        // Ben isn't in Ana's Workspace yet: refused, and his session stays put.
        assert!(!switch_workspace(&ben_session, anas.0).await.unwrap());
        assert_eq!(
            session_user(&ben_session).await.unwrap().unwrap().workspace,
            bens
        );
        assert_eq!(workspaces(&ben_session).await.unwrap().len(), 1);

        let (_, token) = new_invite(anas, "ben@example.com").await.unwrap().unwrap();
        accept_invite(&token, ben, &ben_session).await.unwrap();
        assert_eq!(
            workspaces(&ben_session).await.unwrap(),
            [
                (anas.0, "Ana's Workspace".to_owned(), true),
                (bens.0, "Ben's Workspace".to_owned(), false)
            ]
        );
        assert!(switch_workspace(&ben_session, bens.0).await.unwrap());
        let back = session_user(&ben_session).await.unwrap().unwrap();
        assert_eq!((back.workspace, back.admin), (bens, true));
    }

    #[sqlx::test]
    async fn removing_a_member_hands_their_rows_to_the_admin_and_ends_access(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ben = sign_up("Ben", "ben@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(86_400);
        let (ana_session, ben_session) = ([1u8; 32], [2u8; 32]);
        start_session(ana, &ana_session, later).await.unwrap();
        start_session(ben, &ben_session, later).await.unwrap();
        let workspace = session_user(&ana_session).await.unwrap().unwrap().workspace;
        let (_, token) = new_invite(workspace, "ben@example.com")
            .await
            .unwrap()
            .unwrap();
        accept_invite(&token, ben, &ben_session).await.unwrap();
        sqlx::query(
            "insert into companies (workspace_id, id, name, owner, win_probability,
                 interaction_date, interaction_type, tags)
             values ($1, 'acme', 'Acme', 'Ben', 50, '2026-01-01', 'Call', '{Enterprise}')",
        )
        .bind(workspace.0)
        .execute(pool())
        .await
        .unwrap();
        sqlx::query(
            "insert into deals (workspace_id, company_id, name, value, phase, close_date, owner)
             values ($1, 'acme', 'Renewal', 100, 'Discovery', '2026-02-01', 'Ben')",
        )
        .bind(workspace.0)
        .execute(pool())
        .await
        .unwrap();

        // The last Admin can't be removed: only another Admin could, and no one removes themselves.
        assert_eq!(
            remove_member(workspace, ana, ana).await.unwrap(),
            Err(Refused::Yourself)
        );
        // A Member isn't an Admin, so can't remove one.
        assert_eq!(
            remove_member(workspace, ben, ana).await.unwrap(),
            Err(Refused::Gone)
        );

        remove_member(workspace, ana, ben).await.unwrap().unwrap();
        // Ben's next request finds no session for the Workspace.
        assert!(session_user(&ben_session).await.unwrap().is_none());
        let owners: Vec<String> = sqlx::query_scalar(
            "select owner from companies where workspace_id = $1
             union all select owner from deals where workspace_id = $1",
        )
        .bind(workspace.0)
        .fetch_all(pool())
        .await
        .unwrap();
        assert_eq!(owners, ["Ana", "Ana"]);
        let names: Vec<_> = members(workspace)
            .await
            .unwrap()
            .into_iter()
            .map(|m| m.name)
            .collect();
        assert_eq!(names, ["Ana"]);
        assert_eq!(
            remove_member(workspace, ana, ben).await.unwrap(),
            Err(Refused::Gone)
        );
    }
}
