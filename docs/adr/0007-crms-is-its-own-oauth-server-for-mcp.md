---
status: accepted
---

# CRMS is its own OAuth server for its MCP endpoint

Customers will connect their own AI assistants (Claude, ChatGPT, Cursor) to their Workspace through a remote MCP endpoint at `/mcp` on the same Render service. Remote MCP clients sign in with OAuth 2.1 (authorization code with PKCE, plus dynamic client registration, which Claude uses). A hosted provider (WorkOS, Auth0, Stytch) would add a vendor and a second user store, while CRMS already has Users, Argon2 password hashes and hashed session tokens. So CRMS issues the tokens itself: a consent page, the authorization, token and registration routes, and the metadata documents.

Each Connected App is granted one Workspace and a scope, `read` or `write`; tokens are stored only as hashes, like sessions. Admins see the Connected Apps and can revoke them. The first tools are read-only (search Companies, get a Company, list Deals, the Forecast, list Activities, M23); write tools follow in M26. Tools call the same `features/` functions as the pages and `/api/v1`.

## Consequences

- No new paid service. The Render service must stay awake for clients to connect: UptimeRobot pings `/healthz` on the free plan until the first paying customer, then the service moves to a paid plan.
- The OAuth routes are security code CRMS owns: they get tests for PKCE, redirect URI matching, scope and Workspace checks, and token expiry.
- Until M23, `/mcp` takes API bearer tokens (ADR 0008, which also records what was checked about the `rmcp` crate).
