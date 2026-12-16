---
kind: domain
domain: security
status: active
goal: Detect vulnerabilities, dependency issues, auth anomalies; create patch tasks
cadence: Daily
tags: [security, infra]
---

# Security — Vulnerability & Auth Loop

This domain monitors for security issues and creates remediation tasks.

## Outputs
- CVE/vuln findings → `loop-engineer/artifacts/tickets` (type: security)
- Patch tasks → `loop-engineer/artifacts/tasks` (type: security-patch)
- Auth anomaly signals → `loop-engineer/artifacts/signals` (type: auth-anomaly)
- Run history → this file's `## Timeline`

**Artifacts are public:** record counts and opaque IDs only — never raw IP
addresses, secrets, tokens or internal hostnames.

## Trigger
Runs daily at 03:00 UTC (`0 3 * * *`, timezone UTC).

**Prompt:**
> Run npm audit, check GitHub Dependabot alerts, scan Vercel logs for 401/403 spikes, check auth logs for brute force. Create tickets for CVEs > medium. Create tasks for dependency updates. Create auth-anomaly signals for suspicious patterns.

## Workflow
1. `npm audit --json` → parse for high/critical (run from repo root; `npm audit --omit=dev` is the repo release gate documented in `README.md`)
2. Check GitHub Dependabot alerts for this repository: `gh api repos/MCPVOT/xpequi-api/dependabot/alerts`
3. Vercel logs: grep for 401, 403, rate-limit-exceeded (last 24h)
4. Host/SSH auth logs: check for brute-force patterns only if host access is configured (verify before enabling)
5. For each CVE > medium: create ticket + task
6. For auth spikes (>50 401s/hour from same IP): create auth-anomaly signal — use a redacted/hashed origin identifier, never the raw IP
7. For dependency updates needed: create task with `npm update <pkg>` command
8. Add timeline entry

## Pequi-Specific Checks
- Email sender verification status (provider unverified; SendGrid is not documented in this repository — verify before enabling)
- Wompi webhook checksum validation (SHA-256 per `README.md` / `SECURITY.md`)
- Self-hosted session cookie/token rotation (Clerk was removed in June 2026 per `README.md` / `SYSTEM.md`)
- API key rotation: check `ApiKey.lastUsedAt` > 90d — this model/field is not defined in this repository (no Prisma schema here); confirm the field name against the deployed schema before enabling

## Verify before enabling
- GitHub Dependabot API access requires an authenticated `gh` token with access to `MCPVOT/xpequi-api`.
- Vercel logs and host/SSH auth logs are external systems with no configuration in this repository; confirm access.
- Prisma model/field names (`ApiKey.lastUsedAt`) are not present in this repository; verify against the deployed schema.

## Timeline
- 2026-06-20: Loop contract created. Ready for first run.
- 2026-12-15: Contract audited: fixed repo owner in Dependabot command, removed stale Clerk/Postgres/Redis host-service assumptions, added PII/secret guardrails and verification notes.
