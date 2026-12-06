---
status: superseded by 0005
---

# Every signed-in User sees every Company

CRMS now has Users who sign up with a name, an email and a password. Each could be limited to the Companies they own, but CRMS serves one sales team working one pipeline, and the demo data has no link between Users and Owners. So every signed-in User sees and edits every Company, including the demo data, and the Current User's profile still covers them all.

Signing in is the only gate: anyone without a live session is sent to the landing page, `/welcome`. Sign-up is open to anyone.

## Consequences

- A new User sees the whole pipeline at once, which suits a demo and a small team.
- Anyone who signs up can read and add Companies. Fine while the data is demo data; limit sign-up or add roles before real customer data goes in.
- Read Notifications are still shared by every User (ADR 0002); making them per User is deferred.
- Limiting Users to their own Companies later takes a link from Users to Owners and a new ADR that supersedes this one.
