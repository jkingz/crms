---
status: accepted
---

# Page state lives in the URL and is rendered on the server

crmx keeps its page state (sort key, Owner/Stage filters, Activity Window, which Company's detail sheet or which Owner's profile sheet is open) in a client-side zustand store and filters a copy of every Company in the browser. CRMS puts that same state in the query string (`/?sort=pipeline&stage=Pilot&window=30&company=microsoft`) and has the Topcoat server render the sorted, filtered rows and any open sheet. We chose this because Topcoat is server-rendered first: the browser never needs a copy of the Companies, links and the back button work for free, CSV export reuses the same query string, and swapping the in-memory store for a database in M8 changes no screen.

Short-lived interface state stays in the browser as Topcoat signals: the command palette, filter popovers, the notifications popover and the new-company dialog.

## Consequences

- Every filter or sort change is a navigation, so the table re-renders on the server. Fine at crmx's data size; revisit with pagination if a page gets slow.
- Opening a sheet replays its open transition on page load; closing it is a link back to the URL without `company=` or `profile=`.
- The command palette searches a list already in the page, so it never makes a round trip; that list must stay small (names and ids only).
- Bringing back a client-side store for any of the state above takes a new ADR that supersedes this one.
