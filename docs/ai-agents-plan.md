# AI agents for CRMS: handoff from the Portfolio session (2026-12-18)

## Why
A potential client (building a small team to run AI systems for client businesses) passed because there was
no AI integration work to show. They asked for:
1. A debugging walkthrough: an AI phone agent stopped logging calls into the CRM overnight.
2. A live/GitHub link to something where AI agents work together or connect to several outside tools.
3. A 2-minute Loom walking through it.

Goal: turn CRMS into that project, at zero cost.

## What to build
- **CRMS MCP server**: tools to search leads, create/update contacts, move deals through the pipeline, log notes.
  Lets Claude Desktop or any agent drive the CRM in plain English.
- **AI intake agent**: email / call transcript / web chat in -> LLM extracts contact, company, intent, next step ->
  tool calls create/update the lead in CRMS, post to Slack/Discord, book a follow-up in Google Calendar.
- **Reliability layer** (this is what makes the debugging answer demoable): trace every LLM call, save the raw input
  before the LLM step, retries plus a dead-letter/failed-jobs view, alert on "inputs > 0 but CRM writes = 0 for 2h".
- **Loom**: agent handles a request end to end, then a failure gets caught and retried.

## Free stack (check current limits; free tiers change)
- LLM: Gemini API free tier, Groq free tier, OpenRouter free models, Ollama locally
- Agents/tools: MCP SDK (official Rust SDK `rmcp` fits this repo), or n8n self-hosted
- Voice (optional): browser Web Speech API, local Whisper; Vapi/Retell/Twilio trial credits for a real number
- Tracing/errors: Langfuse (free cloud or self-host), Sentry free
- Hosting: Vercel Hobby (live at https://crms-swart.vercel.app/), Supabase free, Cloudflare Workers, Upstash

## Order
1. Week 1: MCP server + intake agent (pasted email/transcript -> lead in CRMS).
2. Week 2: Slack + Google Calendar tools, tracing, retries, alert.
3. Week 3: README with architecture diagram, Loom, feature it on the portfolio; reply to the client.

## Model answer to the debugging scenario
Calls answered but not logged -> voice side works; the break is between "call ended" and "CRM write".
1. Find when it stopped (last logged call) and line it up with deploys, config changes, credential rotations.
2. Check the voice platform's webhook delivery log for the end-of-call event: sent? status codes? timeouts?
3. Check the receiving endpoint's logs. Usual causes: expired CRM OAuth token/API key, CRM schema change
   (new required field), rate limits, changed webhook URL or expired SSL cert, serverless timeout, or the
   LLM summary step failing (rate limit, retired model, bad JSON) and blocking the write.
4. Fix, then backfill missed calls from the voice platform's call-history API.
5. Prevent: alert on calls > 0 but CRM writes = 0, retries + dead-letter queue, persist the raw call before the LLM step.
