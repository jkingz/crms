---
status: accepted
supersedes: 0002, 0003
---

# Workspaces keep each team's data apart, and all of it lives in Postgres

CRMS becomes a paid SaaS for small B2B sales teams. ADR 0003 let every User see every Company, and ADR 0002 kept the built-in Companies, Owners, Deals, Contacts, Activities and Notifications compiled into the binary, with only added Companies and read Notifications in Postgres. Neither holds once several teams pay for their own data.

Each team gets a **Workspace**. Every row a team owns carries a `workspace_id`, and every `features/` function takes the current Workspace, so one team never sees another's rows. A User can belong to several Workspaces, as an Admin or a Member. Owners become Members: a Deal's Owner is a person who signs in. Companies, Deals, Contacts, Activities and Notifications all move into Postgres and become editable; read Notifications become per User.

Isolation is enforced in the app: every query goes through one helper that adds the Workspace, and a test signs in to one Workspace and tries to read another's rows. Postgres row-level security can be added later as a second layer.

The compiled-in demo data stays, but only as the seed for the **Demo Workspace**: the read-only Workspace the landing page's demo button signs visitors into. It is never reset, because the read-only Demo User can't change it, and it doubles as the public portfolio showcase.

## Consequences

- Neon Postgres stays the database, reached through `DATABASE_URL` (ADR 0002's reasons still hold: free plan doesn't expire, direct connection string for migrations).
- The in-memory copy of stored rows goes: pages read Postgres on each request, so more than one instance can serve. Still compiled in: the demo's avatar and logo files (their URLs change with each build), and, for every Workspace, the Score Cards and the fixed demo date.
- Rate limits are still counted in each instance's memory.
- Companies already added under ADR 0003 move into one Workspace owned by the earliest User, so nothing is lost; the M19 migration says so.
- Sign-up creates a Workspace and starts its trial; joining someone else's needs an invite (M20).
- `/api/v1` and the mobile app gain a Workspace on every request before mobile resumes.
