---
kind: domain
domain: product-growth
status: active
goal: Correlate signals across loops, identify conversion friction, prioritize feature work
cadence: 6h
tags: [product, growth, analytics]
---

# Product-Growth — Signal Correlation Loop

This domain reads ALL signals from the domain loops (support, SEO, security, database) and correlates them with product analytics.

## Inputs (Reads)
- `loop-engineer/artifacts/signals` from ALL loops
- Vercel Analytics / PostHog events (verify before enabling)
- Wompi revenue events (Stripe is not documented in this repository — verify before enabling)
- User session replays (if available)

## Outputs
- Prioritized friction signals → `loop-engineer/artifacts/signals` (type: conversion-friction)
- Feature/fix tasks → `loop-engineer/artifacts/tasks` (type: feature, bugfix)
- Run history → this file's `## Timeline`

## Trigger
Runs every 6 hours (`0 */6 * * *`, UTC).

**Prompt:**
> Read all signals from the past 24h. Cross-reference with analytics: which friction themes correlate with drop-off? Which SEO pages have high traffic but low signup? Create conversion-friction signals. Create tasks for top 3 actionable items.

## Workflow
1. Read all signals from `loop-engineer/artifacts/signals` (last 24h)
2. Group by theme: search, auth, property-details, contact-agent, contracts, payment
3. For each theme, check analytics:
   - Funnel drop-off at that step
   - Session duration on related pages
   - Revenue impact (lost signups × LTV estimate)
4. Create `conversion-friction` signal per theme with:
   - Frequency across loops
   - Estimated revenue impact
   - Suggested fix (UI, backend, content)
5. Create tasks for top 3 by impact
6. Add timeline entry

## Pequi Friction Themes to Watch
| Theme | Signals | Analytics Check |
|-------|---------|-----------------|
| Property contact | support: "can't reach agent" | Visit-request CTA CTR (`POST /api/v1/visits`); no click-to-call or WhatsApp surface is documented in this repository |
| Search results | support: "no results for X" | Search → listing CTR |
| Auth/Signup | support: "verification email not received" | Signup → verified conversion |
| Contract creation | support: "contract tool broken" | AI chat → contract generated (`POST /api/v1/chat`, `POST /api/v1/contracts`) |
| Payment | support: "Wompi failed" | Checkout → success rate |
| Mobile UX | SEO: high mobile bounce | Mobile vs desktop conversion |

## Verify before enabling
- Vercel Analytics, PostHog, Stripe and user session replays are named as inputs but are not configured or verifiable from this repository; only Wompi is documented in `README.md` / `SYSTEM.md`. Confirm access and event schemas before enabling.
- The `analytics-analysis` skill is not stored in this repository; confirm it is installed in the target Hermes profile.

## Timeline
- 2026-06-20: Loop contract created. Ready for first run.
- 2026-12-15: Contract audited: removed undocumented WhatsApp surface, normalized artifact paths, marked external analytics sources unverified.
