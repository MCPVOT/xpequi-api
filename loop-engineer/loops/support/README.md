---
kind: domain
domain: support
status: active
goal: Triage support inbox, reply or escalate, surface product/growth signals
cadence: Hourly
tags: [support, domain]
---

# Support — Inbox Triage

This domain owns the support-triage workflow.

## Outputs (Global Artifact Stores)
- One record per conversation → `loop-engineer/artifacts/tickets`
- Deduplicated feedback/friction themes → `loop-engineer/artifacts/signals`
- Engineering bugs → `loop-engineer/artifacts/tasks`
- Run history → this file's `## Timeline`

**Artifacts are public:** never write customer names, emails, phone numbers,
secrets, or internal hostnames into them. Use opaque references (IDs/hashes).

## Trigger
Runs hourly (`0 * * * *`, UTC).

**Prompt:**
> Pull tickets from the past hour. Triage and handle them according to the support-triage skill.

## Workflow
1. Fetch new and newly active conversations (email, GitHub issues; Intercom if configured — verify before enabling)
2. Review tickets that need follow-up
3. Investigate issues with available tools (DB queries, logs, Vercel)
4. Reply directly when confidence + permissions sufficient
5. Draft response when human approval required
6. Create or update ticket artifact
7. Roll recurring friction into existing signal (dedupe!)
8. Create task for clear engineering bugs
9. Add one concise line to this file's `## Timeline`

## Dedupe Rules
- Returning conversation: match external conversation ID
- Returning customer: match an opaque customer reference (ID or hash); never store a raw email or phone number in a public artifact
- Recurring feedback: increment frequency of existing signal
- **Never create a new signal when theme already exists**

## Tools Available
- `search_properties` — property lookups (MCP tool; clients may namespace it, e.g. `mcp_pequi_search_properties`)
- `geocode` — address resolution (MCP tool; clients may namespace it, e.g. `mcp_pequi_geocode`)
- `terminal` — DB queries, log checks
- `web_search` — docs, external APIs

## Verify before enabling
- Intercom, email inbox and GitHub issue ingestion are external systems with no configuration or credentials in this repository; confirm access and the exact tool names in the target Hermes profile.
- Database queries, log checks and Vercel access used during investigation are external to this repository; confirm read-only access before enabling.
- The `support-triage` skill is not stored in this repository; confirm it is installed in the target Hermes profile before deploying.
- MCP tool names above come from `README.md` ("Available MCP tools"); the `mcp_pequi_*` prefix depends on how the MCP server is registered in the client.

## Timeline
- 2026-06-20: Loop contract created. Ready for first run.
- 2026-12-15: Contract audited: artifact paths, MCP tool names, dedupe/PII rules and run cadence updated.
