# CRMS

A sales CRM where account executives track the Companies they sell to. Built in Rust (Topcoat).

## Language

### People

**Owner**:
The account executive responsible for a Company.
_Avoid_: Rep, assignee, account manager

**User**:
A person who can sign in: a name, an email and a password. Signing up creates one. Every User sees every Company (ADR 0003).
_Avoid_: Member, login ("account" means a Company here)

**Current User**:
The User signed in and viewing the CRM; may or may not be an Owner.
_Avoid_: Me, viewer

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
The count of deals not yet won or lost with a Company.

**Pipeline Value**:
The summed value of a Company's Open Deals.
_Avoid_: Revenue, ARR

**Win Probability**:
The estimated chance, as a percent, that a Company's Open Deals close won.

**Last Interaction**:
The most recent recorded contact with a Company, with its date and a short label.
_Avoid_: Last activity, last touch

**Trend**:
A short series of recent activity counts for a Company, drawn as a sparkline.

**Pipeline Health**:
A Company's Win Probability split across the deal phases Discovery, Evaluation and Procurement, each shown as a percent bar.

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
How recently a Company must have had activity to show in the table: 7, 30, 60 or 90 days (default 90). The toolbar labels it "Last Activity". Measured from a Company's own days-since-activity count, not its Last Interaction date.
_Avoid_: Date range, recency filter

### Inbox

**Notification**:
A message to the Current User about a Company: a mention, Stage change, alert, update or invite.
_Avoid_: Alert (alert is one kind of Notification)
