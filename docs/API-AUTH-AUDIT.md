# API auth & surface audit — `/api/v1`

**v1.1 · 2026-12-30 (UTC)** · scope: the public API surface only (no internal hostnames, paths or
secrets in this file — it lives in a public repo).

Counted from the app's route table (`app/api/v1/**/route.ts`) and the canonical OpenAPI file on
2026-12-30. **Not** a live probe: `xpequi.xyz` has been paused since 2026-12-25 (Vercel Hobby,
`HTTP 402 · DEPLOYMENT_DISABLED`). The last live probe is dated **2026-12-19**.

## The numbers

| Surface | Paths | Operations |
|---|---:|---:|
| App route table `/api/v1/*` | 44 | 49 |
| Public OpenAPI file (`docs/api/openapi.yaml`) | 42 | 45 |
| Not in the public OpenAPI file | 2 (+1 partial) | 4 |

The uncovered paths / operations:

| Path | Ops | Why it is not in the public spec |
|---|---|---|
| `/api/v1/blog-share/claim` | `POST` | Web-app session only (not a public API) |
| `/api/v1/blog-share/stats` | `GET` | Web-app session only (not a public API) |
| `/api/v1/contracts/{id}` | `PUT`, `DELETE` | Handler is session-authenticated; only `GET` is documented (and it is session too) |

## Authentication mechanisms found on `/api/v1`

Two different credentials reach `/api/v1` handlers:

1. **API key** — `Authorization: Bearer pk_live_…`.
   - `checkV1Api(req)` wrapper: c402 gate + API key + tier quota (15 route files: properties,
     barrios, benchmarks, geocode, …).
   - `authenticateApiKey(req)` + `requireScope(auth, scope)` (13 route files: avm/bulk, chat,
     credits, credits/purchase, payments, payments/{id}, monitoring/*, upload, rent-increase,
     subscriptions/api-checkout).
   - `authorizeLegalApi(req, scope)` for the legal corpus (4 route files): scopes `legal:read`
     (search, article, calc) and `legal:ask` (ask).
   - `webhooks:manage` for webhook endpoints (3 route files: `/api/v1/webhooks/endpoints*`, added
     **2026-12-30**). Scope included in AGENTE, CONJUNTO, CONJUNTO_450 and ENTERPRISE (`*`).
   - Scopes seen in the code: `monitoring:read`, `payments:read|write`, `visits:read|write`,
     `upload:write`, `rent:write`, `credits:read`, `chat:write`, `avm:read`, `contracts:write`,
     `webhooks:manage`, `legal:read`, `legal:ask`.
2. **Web session** — cookie `pequi_session` or `Authorization: Bearer <session token>`
   (a *session* token, not an API key). Used by `requireRole(...)`/`requireAuth(...)` and `auth()`.
   - Session-only under `/api/v1`: `/api/v1/contracts` (`GET`), `/api/v1/contracts/{id}`
     (`GET`, `PUT`, `DELETE`), `/api/v1/contracts/{id}/sign`, `/api/v1/contracts/analyze`,
     `/api/v1/contracts/generate`, and `/api/v1/blog-share/*`.
   - Public, no auth: `/api/v1/contracts/templates` (static template list) and
     `/api/v1/properties/feed` (RSS/JSON feed).
   - Mixed: `/api/v1/contracts` — `POST` is API-key (`contracts:write`), `GET` re-exports the
     session handler. `/api/v1/payments` is fully API-key.

## Changed 2026-12-30 — webhooks moved to API-key auth

- `/api/v1/webhooks/endpoints` (`GET`, `POST`), `/api/v1/webhooks/endpoints/{id}` (`DELETE`),
  `/api/v1/webhooks/endpoints/{id}/test` (`POST`) now authenticate with an API key + scope
  `webhooks:manage` (per-tier rate limit: FREE 10 / AGENTE 30 / CONJUNTO 60 / ENTERPRISE 200).
  - Before: they re-exported session routes (`requireAuth`) — a `pk_live_…` key got `401`.
  - The web app keeps using `/api/webhooks/endpoints*` (session) — both surfaces share the same
    handlers (ownership by `userId`, SSRF guard on URLs, HMAC secret shown once).
  - OpenAPI now documents the 3 paths (42 public paths · 45 operations).
- Tests: 12 cases on the v1 webhook routes (401 no key, 403 missing scope, 429 rate limit,
  ownership 403/404, secret once, test delivery).

## Known gaps (priority order)

1. **Contract handlers are session-only** while the README/OpenAPI historically presented them as
   API-key routes. Fix: either wrap `GET/PUT/DELETE /api/v1/contracts/{id}`, `GET /contracts`,
   `sign`, `analyze`, `generate` with `authenticateApiKey` + `contracts:read|write`, or move them
   out of `/api/v1` in the docs. Until then the README marks them **User session**.
2. **`POST /api/v1/bank-verification`** answered `500` before its auth check when called keyless
   (2026-12-19 probe). The handler is behind `checkV1Api`; the 500 is raised before the key check.
3. **OpenAPI drift**: legal corpus, `GET /visits` and the 3 webhook paths were missing; they are
   documented as of this audit. Contracts `PUT`/`DELETE` stay undocumented until their auth is
   decided.
4. **Store naming**: the `/api/health` payload has a `store` check that still probes legacy
   Upstash-style env vars; the ledger and c402 challenges live in Postgres (`c402_challenges`,
   `credit_ledger`). Health reads `not_configured` for that check when the legacy vars are absent —
   cosmetic, not a failure, but the field name is misleading.

## Verified / not verified

- Counts and auth mechanisms: **read from the route table and handlers** on 2026-12-30.
- Webhook v1 routes: unit tests pass (mocked auth/prisma) — **not called live** (site paused).
- Live behaviour: **not re-verified** — deployment paused since 2026-12-25. Last probe 2026-12-19
  (public GETs `200`; keyed routes `401` without a key; `/api/health` healthy).
