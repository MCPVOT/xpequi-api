# API auth & surface audit — `/api/v1`

**v1.0 · 2026-12-30 (UTC)** · scope: the public API surface only (no internal hostnames, paths or
secrets in this file — it lives in a public repo).

Counted from the app's route table (`app/api/v1/**/route.ts`) and the canonical OpenAPI file on
2026-12-30. **Not** a live probe: `xpequi.xyz` has been paused since 2026-12-25 (Vercel Hobby,
`HTTP 402 · DEPLOYMENT_DISABLED`). The last live probe is dated **2026-12-19**.

## The numbers

| Surface | Paths | Operations |
|---|---:|---:|
| App route table `/api/v1/*` | 44 | 49 |
| Public OpenAPI file (`docs/api/openapi.yaml`) | 39 | 41 |
| Not in the public OpenAPI file | 5 | 8 |

The 5 uncovered paths / 8 uncovered operations:

| Path | Ops | Why it is not in the public spec |
|---|---|---|
| `/api/v1/blog-share/claim` | `POST` | Web-app session only (not a public API) |
| `/api/v1/blog-share/stats` | `GET` | Web-app session only (not a public API) |
| `/api/v1/webhooks/endpoints` | `GET`, `POST` | Web-app session only — no API-key path wired |
| `/api/v1/webhooks/endpoints/{id}` | `DELETE` | Web-app session only — no API-key path wired |
| `/api/v1/webhooks/endpoints/{id}/test` | `POST` | Web-app session only — no API-key path wired |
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
   - Scopes seen in the code: `monitoring:read`, `payments:read|write`, `visits:read|write`,
     `upload:write`, `rent:write`, `credits:read`, `chat:write`, `avm:read`, `contracts:write`,
     `legal:read`, `legal:ask`.
2. **Web session** — cookie `pequi_session` or `Authorization: Bearer <session token>`
   (a *session* token, not an API key). Used by `requireRole(...)`/`requireAuth(...)` and `auth()`.
   - Session-only under `/api/v1`: `/api/v1/contracts` (`GET`), `/api/v1/contracts/{id}`
     (`GET`, `PUT`, `DELETE`), `/api/v1/contracts/{id}/sign`, `/api/v1/contracts/analyze`,
     `/api/v1/contracts/generate`, `/api/v1/webhooks/*`, and `/api/v1/blog-share/*`.
   - Public, no auth: `/api/v1/contracts/templates` (static template list) and
     `/api/v1/properties/feed` (RSS/JSON feed).
   - Mixed: `/api/v1/contracts` — `POST` is API-key (`contracts:write`), `GET` re-exports the
     session handler. `/api/v1/payments` is fully API-key.

## Known bugs / gaps (priority order)

1. **Contract handlers are session-only** while the README/OpenAPI historically presented them as
   API-key routes. Fix: either wrap `GET/PUT/DELETE /api/v1/contracts/{id}`, `GET /contracts`,
   `sign`, `analyze`, `generate` with `authenticateApiKey` + `contracts:read|write`, or move them
   out of `/api/v1` in the docs. Until then the README marks them **User session**.
2. **Webhooks are session-only.** Same choice: add an API-key path with a `webhooks:manage` scope,
   or keep them documented as web-app management routes (README now says *User session*).
3. **`POST /api/v1/bank-verification`** answered `500` before its auth check when called keyless
   (2026-12-19 probe). The handler is behind `checkV1Api`; the 500 is raised before the key check.
4. **OpenAPI drift**: 3 operations (`PUT`/`DELETE /contracts/{id}`, `GET /visits`) and the legal
   corpus were missing; legal + `GET /visits` are documented as of this audit. Contracts `PUT`/
   `DELETE` stay undocumented until their auth is decided.
5. **Store naming**: the `/api/health` payload has a `store` check that still probes legacy
   Upstash-style env vars; the ledger and c402 challenges live in Postgres (`c402_challenges`,
   `credit_ledger`). Health reads `not_configured` for that check when the legacy vars are absent —
   cosmetic, not a failure, but the field name is misleading.

## Verified / not verified

- Counts and auth mechanisms: **read from the route table and handlers** on 2026-12-30.
- Live behaviour: **not re-verified** — deployment paused since 2026-12-25. Last probe 2026-12-19
  (public GETs `200`; keyed routes `401` without a key; `/api/health` healthy).
