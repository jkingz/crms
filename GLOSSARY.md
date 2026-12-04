# CRMS

A sales CRM where account executives track the Companies they sell to. Built in Rust (Topcoat).

## Language

### People

**Owner**:
The account executive responsible for a Company. Belongs to exactly one Team.
_Avoid_: Rep, assignee, account manager

**User**:
A person who can sign in: a name, an email and a password. Signing up creates one. Every User sees every Company (ADR 0003).
_Avoid_: Member, login ("account" means a Company here)

**Current User**:
The User signed in and viewing the CRM; may or may not be an Owner.
_Avoid_: Me, viewer

**Team**:
A group of Owners: Strategic AEs, Mid Market or SDR Team. A Team in the sidebar opens the companies table filtered to its Owners. Not a Segment, even though "Mid Market" sounds like one.
_Avoid_: Squad, group, pod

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
The count of a Company's Deals in an open Phase. For the built-in Companies the Deals add up to the stored figure; Companies added with New Company have no Deals and keep the figure entered.

**Pipeline Value**:
The summed value of a Company's Open Deals.
_Avoid_: Revenue, ARR

**Win Probability**:
The estimated chance, as a percent, that a Company's Open Deals close won.

**Last Interaction**:
A Company's newest Activity, with its date and a short label. Companies added with New Company have no Activities and keep the one entered.
_Avoid_: Last activity, last touch

**Trend**:
A short series of recent activity counts for a Company, drawn as a sparkline.

**Pipeline Health**:
A Company's Win Probability split across the open Phases (Discovery, Evaluation and Procurement), each shown as a percent bar.

**Score Card**:
A reviewer's rating of a Company on one dimension (such as business or technical fit): a short verdict and zero to five stars.
_Avoid_: Rating, review

**Company Detail**:
The sheet that slides in over the table with one Company's account summary, Pipeline Health, activity and Score Cards. Opened by `?company=<id>`.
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
One sale in progress with a Company: a name, a value, a Win Probability, a close date, a Phase and an Owner.
_Avoid_: Opportunity, oppty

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
A person at one Company: name, job title, email and phone. Listed at `/contacts`.
_Avoid_: Lead, person, stakeholder

**Activity**:
A Call, Email, Meeting or Note logged with one Company by one Owner on a date. Listed newest first at `/activities`.
_Avoid_: Interaction, touch, event

### Inbox

**Notification**:
A message to the Current User about a Company: a mention, Stage change, alert, update or invite.
_Avoid_: Alert (alert is one kind of Notification)
