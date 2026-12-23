# CRMS

A sales CRM where account executives track the Companies they sell to. Built in Rust (Topcoat).

## Language

### People

**Owner**:
The account executive responsible for a Company. Belongs to exactly one Team. From M19 every Owner is a Member of the Workspace (ADR 0005).
_Avoid_: Rep, assignee, account manager

**User**:
A person who can sign in: a name, an email and a password. Signing up creates one, and a Workspace with them as its Admin, and emails a link that verifies their address; until they open it they can't invite or pay. A User sees only the Workspaces they belong to (ADR 0005).
_Avoid_: Member, login ("account" means a Company here)

**Current User**:
The User signed in and viewing the CRM; may or may not be an Owner.
_Avoid_: Me, viewer

**Team**:
A group of Owners: Strategic AEs, Mid Market or SDR Team. A Team in the sidebar opens the companies table filtered to its Owners. Not a Segment, even though "Mid Market" sounds like one.
_Avoid_: Squad, group, pod

### Workspaces and billing

**Workspace**:
One customer team's own CRM: its Companies, Deals, Contacts, Activities, Notifications and Members. No row is ever seen outside its Workspace (ADR 0005).
_Avoid_: Organization, tenant, account, team (a Team is a group of Owners inside a Workspace)

**Admin**:
A Member who can also invite and remove Members, handle billing, change Reminder and Rule settings, and export or delete the Workspace. The User who creates a Workspace is its first Admin.
_Avoid_: Owner (an Owner is responsible for Companies), superuser

**Member**:
A User who belongs to a Workspace and can see and edit all of its data. Joins by an invite that lasts 7 days.
_Avoid_: Seat holder, teammate

**Invite**:
A link a verified Admin emails from `/members` to bring someone into the Workspace as a Member. It works once, within 7 days, for whoever opens it, after they sign in or sign up.
_Avoid_: Invitation code, referral

**Demo Workspace**:
The read-only Workspace filled with the built-in demo data, which the landing page's demo button signs visitors into as the Demo User. Never reset.
_Avoid_: Sandbox, sample account

**Seat**:
One Member a Workspace pays for each month: US$2.99, €2.99 or ₱169, at least 3 per Workspace (ADR 0006).
_Avoid_: License, user (a User may hold Seats in several Workspaces)

**Connected App**:
An AI assistant or other MCP client a Member has allowed into one Workspace through `/mcp`, with read or write access. Admins can revoke it (ADR 0007). Until M23 an assistant connects with a Member's own API token instead, which always has write access and isn't listed (ADR 0008).
_Avoid_: Integration, connector, token

### Automation

**Reminder**:
A Notification CRMS raises on its own: a Company with no Activity for 14 days (Admins can change the number), or a Deal 7 days before its close date.
_Avoid_: Alert (an alert is one kind of Notification), nudge

**Digest**:
The daily email at 8am in a User's time zone listing their new Notifications and Reminders. Each User can turn it off.
_Avoid_: Newsletter, summary

**Rule**:
A "when this happens, do that" setting an Admin turns on from a fixed list, such as "a Deal moves to Procurement: notify the Admins". There is no editor for custom Rules.
_Avoid_: Workflow, automation, trigger

### Companies

**Company**:
An organization the sales team sells to, tracked as one row in the companies table.
_Avoid_: Account, customer, client, lead

**Segment**:
The size class of a Company: Enterprise, Mid-Market, SMB or Strategic. Every Company has exactly one.
_Avoid_: Tier, size

**Stage**:
A sales motion open with a Company: New Logo, Upsell, Expansion, Renewal, Pilot, Co-Sell or Land & Expand. A Company has zero or more at once.
_Avoid_: Pipeline stage, status

**Tag**:
The coloured label showing a Company's Segment or one of its Stages.

**Open Deals**:
The count of a Company's Deals in an open Phase. New Company creates that many Discovery Deals, sharing the Pipeline Value entered.

**Pipeline Value**:
The summed value of a Company's Open Deals.
_Avoid_: Revenue, ARR

**Win Probability**:
The estimated chance, as a percent, that a Company's Open Deals close won.

**Last Interaction**:
A Company's newest Activity, with its date and a short label. A Company with no Activities keeps the one entered in New Company.
_Avoid_: Last activity, last touch

**Trend**:
A short series of recent activity counts for a Company, drawn as a sparkline.

**Pipeline Health**:
A Company's Win Probability split across the open Phases (Discovery, Evaluation and Procurement), each shown as a percent bar.

**Score Card**:
A reviewer's rating of a Company on one dimension (such as business or technical fit): a short verdict and zero to five stars.
_Avoid_: Rating, review

**Company Detail**:
The sheet that slides in over the table with one Company's account summary, Pipeline Health, activity and Score Cards, where a Member also adds a Deal to it, edits it or deletes it. Opened by `?company=<id>`.
_Avoid_: Drawer, side panel, modal

**New Company**:
The dialog that adds a Company: logo, name, Segment, Stage, Owner, Pipeline Value, Open Deals, Win Probability and Last Interaction. Added Companies and their uploaded logos are stored in Postgres.
_Avoid_: Create form, add dialog

**Owner Profile**:
The sheet with one Owner's contact details, pipeline totals and Companies, opened by `?profile=<name>` from the Owner column, the Company Detail or the Current User. For the Current User it covers every Company. Only one of it and the Company Detail is open at a time.
_Avoid_: User page, account page

**Activity Window**:
How recently a Company must have had activity to show in the table: 7, 30, 60 or 90 days (default 90). The toolbar labels it "Last Activity". Measured in days since a Company's newest Activity.
_Avoid_: Date range, recency filter

### Deals

**Deal**:
One sale in progress with a Company: a name, a value, a Win Probability, a close date, a Phase and an Owner. A Deal not given its own Win Probability or Owner (the ones New Company creates) follows the Company's.
_Avoid_: Opportunity, oppty

**New Deal**:
The dialog, opened from the Company Detail, that adds a Deal to that Company: name, value, Win Probability, close date, Phase and Owner.
_Avoid_: Create form, add dialog

**Phase**:
Where a Deal is in the pipeline: Discovery, Evaluation and Procurement are open; Won and Lost are closed. Not a Stage.
_Avoid_: Pipeline stage, step, status

**Deals Board**:
The page (`/deals`) with one column per Phase and one card per Deal.
_Avoid_: Kanban, pipeline view

**Forecast**:
The page (`/forecast`) that totals Deals closing in one quarter per Owner: Open (summed value of open Deals), Weighted (value times Win Probability) and Won.
_Avoid_: Projection, quota

### People at Companies

**Contact**:
A person at one Company: name, job title, email and phone; only the name is required. Listed at `/contacts`, where a Member adds and edits them in a sheet opened by `?contact=new` or `?contact=<id>`.
_Avoid_: Lead, person, stakeholder

**Activity**:
A Call, Email, Meeting or Note logged with one Company by one Owner on a date. Listed newest first at `/activities`, where a Member logs one in a sheet opened by `?activity=new`.
_Avoid_: Interaction, touch, event

**Inbound Call**:
A voice agent's ended phone call as it reached CRMS, saved raw before anything processes it, with a status: `received` first, then `processed` once an LLM has turned it into a Call Activity, or `failed` with the reason. A `failed` one is retried on a schedule up to 5 attempts, and a Member can Replay it at any time. Listed newest first at `/intake` for Members of the intake Workspace. Not a Call: processing one makes a Call Activity.
_Avoid_: Call (that is a kind of Activity), webhook, event

### Inbox

**Notification**:
A message to a Workspace about one of its Companies: a mention, Stage change, alert, update or invite. One alert is about no Company: Inbound Calls arrive but none has been processed for 2 hours. Each User reads it for themselves.
_Avoid_: Alert (alert is one kind of Notification)
