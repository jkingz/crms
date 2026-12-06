---
status: accepted
---

# PayMongo takes payments; CRMS keeps the subscription

CRMS charges per Seat per month. The business is in the Philippines, where Stripe can't reliably open an account for a local company (the workaround is a US company through Stripe Atlas). A merchant of record (Paddle, Polar) would also handle EU VAT, but for now a Philippine gateway is chosen: **PayMongo**, built against its test mode first.

The subscription lives in CRMS, not in the gateway: plan, Seats, currency, status (trialing, active, past due, read-only) and the end of the paid period are rows in Postgres. PayMongo only takes payments and reports them by webhook; all its code sits in one `features/` module. A Workspace that stops paying turns read-only: its data is kept, editing is locked.

Prices are fixed per currency, not converted live: US$2.99, €2.99 or ₱169 per Seat per month, at least 3 Seats, after a 14-day trial. The pricing page picks the currency from the visitor's country, with a switcher. If PayMongo charges only in pesos, non-Philippine customers see the price with "charged as ₱169".

## Consequences

- Swapping the gateway later touches one module and the webhook route. Saved cards usually can't move, so customers re-enter them once.
- A swap needs a new ADR, an update to the public list of services that handle data, and an email to customers ahead of the change, as the DPA promises.
- Unverified before M22: PayMongo's test mode, recurring billing, the currencies it charges in and its fees. If test mode or recurring billing is missing, this ADR is revisited, not quietly worked around.
- VAT and tax on sales to the EU and US are CRMS's job, not the gateway's.
