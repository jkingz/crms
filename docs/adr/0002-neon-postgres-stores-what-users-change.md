---
status: superseded by 0005
---

# Neon Postgres stores what users change; built-in data stays in the code

Added Companies (with uploaded logos) and read Notifications were lost on every restart, and the free Render web service restarts whenever it sleeps. We store them in a Neon Postgres database, chosen over Render Postgres because Render's free database expires after 30 days and is then deleted, while Neon's free plan doesn't expire and scales to zero like the web service. The cost is a second vendor: `DATABASE_URL` is set by hand in the Render dashboard, and the Neon project should sit in the Render service's region (Oregon, `aws-us-west-2`) to keep queries fast.

Only what users change goes in the database: the `companies` table holds Companies added with the New Company form, and `read_notifications` the Notifications marked read. The built-in sample Companies, Owners and Notification text stay compiled into the binary, as they were converted from crmx, because nothing edits them; moving them would add seed code and change no screen.

At startup the server runs the embedded migrations (`migrations/`, via `sqlx::migrate!`), then loads the stored rows into memory. Every change is written to Postgres first and shown only once the write succeeds. The page functions keep their signatures, so no screen changed (ADR 0001).

## Consequences

- `DATABASE_URL` is required to run the app and its tests (`#[sqlx::test]` makes a fresh database per test). CI runs a Postgres service; tests never touch Neon.
- Use Neon's direct connection string, not the pooled (`-pooler`) one: migrations take a session-level advisory lock, which a transaction-mode pooler doesn't keep. Neon requires TLS (`sslmode=require`), which the sqlx build includes.
- After Neon suspends an idle database, the first query waits for it to wake (typically under a second).
- The in-memory copy is right only while one instance serves. Scaling out means reading from Postgres on each request instead.
- When Owners, users or edits to built-in Companies arrive (sign-in, M8), they move into the database with a new migration, and this ADR is superseded.
