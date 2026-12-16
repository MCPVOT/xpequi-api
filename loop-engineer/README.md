# Loop Engineer Setup for Pequi

Based on: https://github.com/JayZeeDesign/loop-engineer-template
Adapted for: Pequi AI Real Estate Platform (xpequi.xyz)

## What is Loop Engineering?

**Loop Engineer** = designing systems where agents:
1. **Notice** something worth working on
2. **Investigate** it
3. **Take action**
4. **Record** what happened
5. **Verify** whether it worked
6. **Use that result** to decide what to do next

**Not** just prompting agents manually. It's building a self-improving system.

## Two-Layer Architecture

```
┌─────────────────────────────────────────────┐
│           OUTER LOOP (Loop Engineer)        │
│  - What triggers the agent                  │
│  - State preserved across sessions          │
│  - How loops share information              │
│  - How outcomes are monitored               │
│  - How the system gets better over time     │
└─────────────────────────────────────────────┘
                    │
                    ▼
┌─────────────────────────────────────────────┐
│            INNER LOOP (Agent Runtime)       │
│  - Given task → complete it reliably        │
│  - Context, skills, tools, decomposition    │
│  - Claude Code, Codex, Hermes agents        │
└─────────────────────────────────────────────┘
```

## Pequi's Loop Domains

Each entry in `loops.json` has a `domain` matching `loops/<domain>/README.md`
frontmatter and a `skills` list naming the Hermes skill that implements it.
Those skills are not stored in this repository; confirm they are installed in
the target Hermes profile before deploying.

| Loop (domain) | Cron job | Trigger | Cadence | Output Artifacts |
|---------------|----------|---------|---------|------------------|
| **Support** | `support-triage` | New support conversations | Hourly (`0 * * * *`) | `loop-engineer/artifacts/tickets`, `loop-engineer/artifacts/signals` (friction themes) |
| **SEO** | `seo-research` | Keyword gaps, traffic drops | Daily 02:00 UTC (`0 2 * * *`) | `loop-engineer/artifacts/signals` (content gaps), `loop-engineer/artifacts/tasks` (pages to create) |
| **Product-Growth** | `analytics-analysis` | Analytics events, signal correlations | Every 6h (`0 */6 * * *`) | `loop-engineer/artifacts/signals` (conversion gaps), `loop-engineer/artifacts/tasks` (feature work) |
| **Security** | `security-audit` | Vuln scans, dependency alerts | Daily 03:00 UTC (`0 3 * * *`) | `loop-engineer/artifacts/tickets` (CVEs), `loop-engineer/artifacts/tasks` (patches) |
| **Database** | `postgres-analysis` | Slow queries, migration needs | Every 12h, 04:00 and 16:00 UTC (`0 4,16 * * *`) | `loop-engineer/artifacts/signals` (perf issues), `loop-engineer/artifacts/tasks` (indexes) |

There is no deploy loop in `loops.json` or `loops/`; CI checks are defined in
`.github/workflows/`.

## Artifact Structure

```
loop-engineer/
├── artifacts/            # Created/updated by loop runs
│   ├── signals/          # Structured friction/opportunity observations
│   ├── tickets/          # One per conversation/issue
│   ├── tasks/            # Engineering work items
│   └── docs/             # Synthesized knowledge
├── loops/
│   ├── support/README.md        # Loop contract + ## Timeline run history
│   ├── seo/README.md
│   ├── product-growth/README.md
│   ├── security/README.md
│   └── database/README.md
├── templates/
│   ├── signal.md
│   ├── ticket.md
│   └── task.md
├── loops.json            # Cron job definitions (domains, schedules, prompts)
├── deploy-loops.sh       # Creates the Hermes cron jobs
├── self-verifying-loop.json
└── LOGS.md               # Global cross-domain log
```

**Artifacts are public.** This directory is tracked in a public repository:
artifacts must never contain customer names, emails, phone numbers, secrets,
API keys, connection strings, internal hostnames, or machine paths. Use
opaque references (IDs/hashes) instead.

## Quick Start

```bash
# 1. Read the contract for a loop
cat loop-engineer/loops/support/README.md

# 2. Create a cron job manually (or run deploy-loops.sh below)
hermes cron create "0 * * * *" \
  "Pull tickets from the past hour. Triage per the support loop contract in loop-engineer/loops/support/README.md." \
  --name "support-triage" \
  --skill "support-triage" \
  --workdir "$PWD" \
  --timezone UTC \
  --deliver local

# 3. Check artifacts after a run (directories are created by the runs)
ls loop-engineer/artifacts/signals/
ls loop-engineer/artifacts/tickets/
```

## Deploy

Run from the repository root. Requires `jq` and the `hermes` CLI:

```bash
bash loop-engineer/deploy-loops.sh
```

Set `PEQUI_WORKDIR=/absolute/path/to/repo` to run jobs from another checkout.
The script checks that every `domain` in `loops.json` has a matching
`loop-engineer/loops/<domain>/README.md` with the same frontmatter `domain`.
Re-running it creates new jobs with the same names rather than updating
existing ones: check `hermes cron list` for IDs and remove old jobs with
`hermes cron remove <job-id>` before re-deploying. To trigger a job
immediately: `hermes cron run <job-id>`.

Note: the Hermes cron CLI has no per-job toolset flag. The `toolsets` entries
in `loops.json` are informational only and are not applied by
`deploy-loops.sh`.

## Verification status

External integrations named in loop contracts — Intercom/email ingestion,
Google Search Console, Ahrefs/SEMrush, Vercel Analytics, PostHog, Stripe and
SendGrid — are not configurable or verifiable from this repository. Each loop
README has a "Verify before enabling" section; confirm access before relying
on a loop. Wompi and the `/api/v1/*` endpoints referenced in the contracts are
documented in `README.md`, `SYSTEM.md` and `docs/api/openapi.yaml`.
