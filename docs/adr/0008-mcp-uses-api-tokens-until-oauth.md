---
status: accepted
---

# The MCP endpoint takes API bearer tokens until OAuth is built

`/mcp` ships in M28, ahead of the OAuth server ADR 0007 plans for M23. It accepts the bearer token `/api/v1/auth` already issues, and offers four tools: search Companies, get a Company, list Activities and log an Activity. This defers ADR 0007, which stays the target: OAuth is a consent page, four routes and their security tests, and the AI call intake demo needs one Member's assistant to connect, not any customer's.

The `rmcp` crate (3.17) does the protocol. ADR 0007 left it unverified: its streamable HTTP service takes and returns plain `http` types, so it runs inside a Topcoat route with no adapter. It runs stateless with JSON answers, because on Vercel the next request may reach another instance. Its OAuth features cover clients, not issuing tokens, so M23 still writes those routes.

## Consequences

- A token is the Member's own session: it reaches the Workspace that session is on, it can write, and it ends when idle or after 30 days. No scope limits it to reading.
- Admins can't see or revoke one assistant. Removing the Member, or that Member resetting their password, ends it.
- Clients that only sign in with OAuth can't connect. Claude Desktop goes through the `mcp-remote` bridge, which sends the token as a header.
- M23 replaces the token check in `src/app/mcp.rs`; the tools stay.
