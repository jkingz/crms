//! Contacts: people at the Companies (see GLOSSARY.md). Each Workspace's Contacts are read from
//! Postgres on every request (ADR 0005); the Demo Workspace's are 1 to 3 per built-in Company,
//! built from fixed name lists.

use sqlx::PgConnection;

use crate::features::{
    companies::{COMPANIES, Company, Segment, Tag, companies},
    db::{WorkspaceId, in_workspace, pool},
    users::valid_email,
};

#[derive(Clone, Debug)]
pub struct Contact {
    pub id: i64,
    pub name: String,
    pub title: String,
    pub company: Company,
    pub email: String,
    pub phone: String,
}

const FIRST: [&str; 12] = [
    "Ava", "Ben", "Chen", "Dana", "Eli", "Farah", "Gus", "Hana", "Ivan", "Jade", "Kofi", "Lea",
];
const LAST: [&str; 10] = [
    "Ortiz", "Patel", "Quinn", "Rossi", "Sato", "Turner", "Usman", "Vega", "Weber", "Young",
];
const TITLES: [&str; 6] = [
    "VP Sales",
    "Head of Procurement",
    "CTO",
    "Operations Manager",
    "Finance Director",
    "IT Security Lead",
];

/// The Demo Workspace's Contacts, in the built-in Companies' order.
fn build(companies: &[Company]) -> Vec<Contact> {
    let mut out = Vec::new();
    let mut n = 0;
    for (ci, c) in companies.iter().enumerate() {
        for _ in 0..=ci % 3 {
            let (first, last) = (FIRST[n % FIRST.len()], LAST[(n * 7) % LAST.len()]);
            out.push(Contact {
                id: 0,
                name: format!("{first} {last}"),
                title: TITLES[n % TITLES.len()].to_owned(),
                company: c.clone(),
                email: format!(
                    "{}.{}@{}.com",
                    first.to_lowercase(),
                    last.to_lowercase(),
                    c.id
                ),
                phone: format!(
                    "+1 (415) {:03}-{:04}",
                    200 + n * 13 % 700,
                    1000 + n * 389 % 9000
                ),
            });
            n += 1;
        }
    }
    out
}

/// Seeds the Demo Workspace's built-in Companies with their Contacts, unless a Company has some
/// already. Runs inside [`crate::features::companies::seed_demo`]'s transaction.
pub async fn seed_demo(tx: &mut PgConnection) -> sqlx::Result<()> {
    let contacts = build(&COMPANIES[..]);
    let column = |f: fn(&Contact) -> String| contacts.iter().map(f).collect::<Vec<_>>();
    sqlx::query(
        "insert into contacts (workspace_id, company_id, name, title, email, phone)
         select w.id, c.company_id, c.name, c.title, c.email, c.phone
         from workspaces w,
              unnest($1::text[], $2::text[], $3::text[], $4::text[], $5::text[])
                  with ordinality as c(company_id, name, title, email, phone, n)
         where w.demo and not exists (
             select 1 from contacts x where x.workspace_id = w.id and x.company_id = c.company_id
         )
         order by c.n",
    )
    .bind(column(|c| c.company.id.clone()))
    .bind(column(|c| c.name.clone()))
    .bind(column(|c| c.title.clone()))
    .bind(column(|c| c.email.clone()))
    .bind(column(|c| c.phone.clone()))
    .execute(tx)
    .await?;
    Ok(())
}

/// The Contact form's fields, as sent.
#[derive(serde::Deserialize)]
pub struct ContactInput {
    pub company: String,
    pub name: String,
    pub title: String,
    pub email: String,
    pub phone: String,
}

/// Adds a Contact to a Company of the Workspace, or saves the Contact `id`, through `db` (the
/// pool, or a transaction). `false` means the Workspace has no such Company or Contact.
pub async fn save_contact<'c>(
    db: impl sqlx::PgExecutor<'c>,
    workspace: WorkspaceId,
    id: Option<i64>,
    input: ContactInput,
) -> sqlx::Result<Result<bool, &'static str>> {
    let [name, title, email, phone] =
        [&input.name, &input.title, &input.email, &input.phone].map(|v| v.trim());
    if !(1..=120).contains(&name.chars().count()) {
        return Ok(Err("Enter a name of up to 120 characters."));
    }
    if title.chars().count() > 120 {
        return Ok(Err("Keep the title under 120 characters."));
    }
    if !email.is_empty() && !valid_email(email) {
        return Ok(Err("Enter a valid email address."));
    }
    if phone.chars().count() > 40 {
        return Ok(Err("Keep the phone number under 40 characters."));
    }
    // Both read the Company from the Workspace, so another Workspace's is never joined.
    let saved = match id {
        None => in_workspace::<(i64,)>(
            "insert into contacts (workspace_id, company_id, name, title, email, phone)
             select workspace_id, id, $3, $4, $5, $6 from companies
             where workspace_id = $1 and id = $2
             returning id",
            workspace,
        ),
        Some(_) => in_workspace(
            "update contacts x set company_id = c.id, name = $3, title = $4, email = $5, phone = $6
             from companies c
             where c.workspace_id = $1 and c.id = $2
               and x.workspace_id = c.workspace_id and x.id = $7
             returning x.id",
            workspace,
        ),
    }
    .bind(&input.company)
    .bind(name)
    .bind(title)
    .bind(email)
    .bind(phone);
    let saved = match id {
        None => saved,
        Some(id) => saved.bind(id),
    };
    Ok(Ok(saved.fetch_optional(db).await?.is_some()))
}

/// A Workspace's Contacts, in the order they were added.
pub async fn contacts(workspace: WorkspaceId) -> sqlx::Result<Vec<Contact>> {
    let companies = companies(workspace).await?;
    let rows: Vec<(i64, String, String, String, String, String)> = in_workspace(
        "select id, company_id, name, title, email, phone from contacts
         where workspace_id = $1 order by id",
        workspace,
    )
    .fetch_all(pool())
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, company, name, title, email, phone)| {
            Some(Contact {
                id,
                company: companies.iter().find(|c| c.id == company)?.clone(),
                name,
                title,
                email,
                phone,
            })
        })
        .collect())
}

/// The Contacts the page shows: `None` is every Owner (the Company's) or Segment.
pub async fn filter_contacts(
    workspace: WorkspaceId,
    owner: Option<&str>,
    segment: Option<Segment>,
) -> sqlx::Result<Vec<Contact>> {
    let mut rows = contacts(workspace).await?;
    rows.retain(|c| owner.is_none_or(|o| c.company.owner == o));
    rows.retain(|c| segment.is_none_or(|s| c.company.tags.contains(&Tag::Segment(s))));
    Ok(rows)
}

/// The Contacts badge: the Workspace's Contacts.
pub async fn contact_count(workspace: WorkspaceId) -> sqlx::Result<usize> {
    let (n,): (i64,) = in_workspace(
        "select count(*) from contacts where workspace_id = $1",
        workspace,
    )
    .fetch_one(pool())
    .await?;
    Ok(usize::try_from(n).unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::features::{
        companies::{NewCompany, add_company},
        db::demo_workspace,
        users,
    };

    #[test]
    fn one_to_three_contacts_per_company_with_unique_emails() {
        let all = build(&COMPANIES[..]);
        for c in COMPANIES.iter() {
            let n = all.iter().filter(|x| x.company.id == c.id).count();
            assert!((1..=3).contains(&n), "{}: {n}", c.id);
        }
        let mut emails: Vec<_> = all.iter().map(|c| c.email.as_str()).collect();
        let total = emails.len();
        emails.sort_unstable();
        emails.dedup();
        assert_eq!(emails.len(), total);
    }

    #[sqlx::test]
    async fn the_demo_workspace_holds_the_built_in_contacts_and_filters_them(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        // Seeding again changes nothing.
        crate::features::companies::seed_demo().await.unwrap();
        let ws = demo_workspace().await.unwrap();
        let key = |c: &Contact| {
            (
                c.company.id.clone(),
                c.name.clone(),
                c.title.clone(),
                c.email.clone(),
                c.phone.clone(),
            )
        };
        let stored = contacts(ws).await.unwrap();
        assert_eq!(
            stored.iter().map(key).collect::<Vec<_>>(),
            build(&COMPANIES[..]).iter().map(key).collect::<Vec<_>>()
        );
        assert_eq!(contact_count(ws).await.unwrap(), stored.len());

        let all = filter_contacts(ws, None, None).await.unwrap();
        assert_eq!(all.len(), stored.len());
        let noah = filter_contacts(ws, Some("Noah Lee"), None).await.unwrap();
        assert!(!noah.is_empty() && noah.iter().all(|c| c.company.owner == "Noah Lee"));
        let smb = filter_contacts(ws, None, Some(Segment::Smb)).await.unwrap();
        assert!(!smb.is_empty());
        assert!(
            smb.iter()
                .all(|c| c.company.tags.contains(&Tag::Segment(Segment::Smb)))
        );
        assert!(
            filter_contacts(ws, Some("Nobody"), None)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[sqlx::test]
    async fn another_workspaces_contacts_never_appear(db: sqlx::PgPool) {
        crate::features::db::init(db).await.unwrap();
        let ana = users::sign_up("Ana", "ana@example.com", "correct horse")
            .await
            .unwrap()
            .unwrap();
        let ws = WorkspaceId(
            sqlx::query_scalar("select workspace_id from memberships where user_id = $1")
                .bind(ana)
                .fetch_one(pool())
                .await
                .unwrap(),
        );
        assert!(contacts(ws).await.unwrap().is_empty());
        assert_eq!(contact_count(ws).await.unwrap(), 0);

        let acme = add_company(
            ws,
            NewCompany {
                name: "Acme".into(),
                ..NewCompany::default()
            },
        )
        .await
        .unwrap()
        .unwrap();
        sqlx::query(
            "insert into contacts (workspace_id, company_id, name, title, email, phone)
             values ($1, $2, 'Wile Coyote', 'CTO', 'wile@acme.com', '+1')",
        )
        .bind(ws.0)
        .bind(&acme.id)
        .execute(pool())
        .await
        .unwrap();

        let mine = contacts(ws).await.unwrap();
        assert_eq!(
            mine.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(),
            ["Wile Coyote"]
        );
        assert_eq!(contact_count(ws).await.unwrap(), 1);
        let demo = demo_workspace().await.unwrap();
        assert!(
            contacts(demo)
                .await
                .unwrap()
                .iter()
                .all(|c| c.name != "Wile Coyote")
        );
        assert_eq!(
            contact_count(demo).await.unwrap(),
            build(&COMPANIES[..]).len()
        );
    }
}
