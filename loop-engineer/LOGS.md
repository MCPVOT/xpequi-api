# Global Loop Logs

Cross-domain context log. Entries link to artifacts by filename or `[TYPE-ID]`.

---

## 2026-06-20 · Verification Flow Verified Working · [verify] #auth
What: Full auth workflow reported tested with all 7 auth endpoints live. Signal closed.
Refs: [[loop-engineer/artifacts/signals/email-verification-dropoff.md]]

## 2026-06-20 · Security Sweep: Public Repo PII/Secret Audit · [security] #sweep
What: Scanned public docs and files. Removed a stale public server address and a Tailscale address from public files. Zero secrets, tokens, or credentials found; zero hardcoded IPs remain. Public repo now gated by `scripts/pii-scan.sh`.
Refs: [[scripts/pii-scan.sh]]

## 2026-06-20 · Loop System Audit · [audit] #loops
What: Audited loop configuration and deployment. Five domain loops configured plus a health monitor. support-triage hit rate limits (429) under load; a health monitor produced false negatives and was fixed (all services were running; script exited 0).
Refs: [[loop-engineer/loops.json]], [[loop-engineer/README.md]]

## 2026-12-15 · Loop Engineer Documentation Audit · [audit] #loops
What: Audited `loop-engineer/` against this repository at `9795924`: README, `loops.json`, `self-verifying-loop.json`, `deploy-loops.sh`, templates, all five loop contracts and the existing signal artifact. Checked file paths, referenced `/api/v1/*` endpoints against `docs/api/openapi.yaml` and `README.md`, MCP tool names, Hermes cron CLI flags/schedules, schedule vs README cadence, environment/secret variable names, model/provider names, YAML frontmatter, PII/secret exposure and cross-loop coherence. Date UTC.
Fixed:
- README: dropped the non-existent Deploy loop from the table; corrected cron job names to the skills used; normalized artifact paths; removed non-existent per-loop `LOG.md`; fixed the `hermes cron create` example (`--skill`, positional schedule/prompt, valid schedule, `--timezone UTC`, `--deliver local`); added deploy, public-repo PII and verification-status notes.
- `loops.json`: changed `hourly` to `0 * * * *` (Hermes cron rejects `hourly`); added matching `domain` and `timezone` fields; aligned job names with the referenced skills; replaced stale host/SSH and raw-IP wording; added no-PII/no-secret constraints.
- `deploy-loops.sh`: fixed invalid `--skills`, `--prompt`, `--enabled-toolsets` flags (the CLI has `--skill`, positional schedule/prompt, no per-job toolset flag); added jq/hermes/file/absolute-workdir checks and domain-vs-folder/frontmatter validation; removed the invalid `hermes cron run --name` hint.
- Loop contracts: normalized `/artifacts/...` paths; fixed the Dependabot command to target the public repository; removed stale Clerk auth, host PostgreSQL/Redis service and local backup-directory claims in favor of the documented Neon/Upstash stack; removed undocumented WhatsApp surface; added per-loop "Verify before enabling" notes for unverified external services (Intercom, Search Console, Ahrefs/SEMrush, Vercel Analytics, PostHog, Stripe, SendGrid).
- Templates/artifact: quoted YAML placeholders; replaced raw `customer_email` with an opaque `customer_ref` in the ticket template; fixed invalid YAML in the signal artifact (`resolution` now quoted) and removed personal names/addresses and undocumented endpoint claims.
- `self-verifying-loop.json`: marked upstream template metrics/models/feeds as unverified example data, not Pequi results.
Refs: [[loop-engineer/README.md]], [[loop-engineer/loops.json]], [[loop-engineer/deploy-loops.sh]], [[loop-engineer/LOGS.md]], [[loop-engineer/artifacts/signals/email-verification-dropoff.md]]

## 2026-12-16 · Performance & Correctness Sweep · [perf/security] #sweep
What: Read-only audits of the Pequi app (perf + correctness) produced 21 perf findings and 26 bug findings;
three fix waves shipped with gates (typecheck, unit suite, production build) and live endpoint checks.
Highlights: contract tools scoped to owner (no guest writes), profile responses no longer serialize credential
hashes, client-supplied system prompts rejected, contract signing made atomic, session lookups select minimal
user fields, Redis read-through wired with in-memory L1 (off in tests), homepage ISR restored, listing pages
server-render the first page, session hygiene (sliding expiry, revoke-all, expired-token cleanup).
Documentation: both audits kept in the app repo under `docs/uiux/` with a fixed/open status section.
Refs: [[loop-engineer/loops/security/README.md]], [[loop-engineer/loops/product-growth/README.md]]
