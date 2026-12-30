# API auth & surface audit — `/api/v1`

**v1.2 · 2026-12-30 (UTC)** · scope: the public API surface only (no internal hostnames, paths or
secrets in this file — it lives in a public repo).

Counted from the app's route table (`app/api/v1/**/route.ts`) and the canonical OpenAPI file on
2026-12-30. **Not** a live probe: `xpequi.xyz` has been paused since 2026-12-25 (Vercel Hobby,
`HTTP 402 · DEPLOYMENT_DISABLED`). The last live probe is dated **2026-12-19**.

## The numbers

| Surface | Paths | Operations |
|---|---:|---:|
| App route table `/api/v1/*` | 44 | 49 |
| Public OpenAPI file (`docs/api/openapi.yaml`) | 42 | 47 |
| Not in the public OpenAPI file | 2 | 2 |

The uncovered operations are both **web-app session only** (not public API):

| Path | Ops | Why it is not in the public spec |
|---|---|---|
| `/api/v1/blog-share/claim` | `POST` | Web-app session only (not a public API) |
| `/api/v1/blog-share/stats` | `GET` | Web-app session only (not a public API) |

## Authentication mechanisms found on `/api/v1`

Two credentials still reach `/api/v1` handlers; the contract routes moved to API keys (change log
below):

1. **API key** — sent as an `Authorization: Bearer` token (a `pk_live_…` key from the dashboard).
   - `checkV1Api(req)` wrapper: c402 gate + API key + tier quota (15 route files: properties,
     barrios, benchmarks, geocode, …).
   - `authenticateApiKey(req)` + `requireScope(auth, scope)` (13 route files: avm/bulk, chat,
     credits, credits/purchase, payments, payments/{id}, monitoring/*, upload, rent-increase,
     subscriptions/api-checkout).
   - `authorizeLegalApi(req, scope)` for the legal corpus (4 route files): scopes `legal:read`
     (search, article, calc) and `legal:ask` (ask).
   - `webhooks:manage` for webhook endpoints (3 route files: `/api/v1/webhooks/endpoints*`, added
     **2026-12-30**). Scope included in AGENTE, CONJUNTO, CONJUNTO_450 and ENTERPRISE (`*`).
   - `resolveContractAuth(req, scope)` for the contract handlers (5 handlers, **2026-12-30**):
     `/api/v1/*` requires an API key — reads accept `contracts:read` or `contracts:write`, writes
     (`POST`/`PUT`/`DELETE`, sign, analyze, generate) require `contracts:write`; per-tier rate
     limit FREE 10 / AGENTE 30 / CONJUNTO 60 / CONJUNTO_450 100 / CONSTRUCTORA 200 / ENTERPRISE
     200. The same handlers under `/api/contracts/*` keep the NextAuth session.
   - Scopes seen in the code: `monitoring:read`, `payments:read|write`, `visits:read|write`,
     `upload:write`, `rent:write`, `credits:read`, `chat:write`, `avm:read`, `contracts:write`,
     `webhooks:manage`, `legal:read`, `legal:ask`.
2. **Web session** — cookie `pequi_session` or a `Bearer` session token (a *session* token, not an
   API key). Used by `requireRole(...)`/`requireAuth(...)` and `auth()`.
   - Session-only under `/api/v1`: `/api/v1/blog-share/*` only.
   - Public, no auth: `/api/v1/contracts/templates` (static template list) and
     `/api/v1/properties/feed` (RSS/JSON feed).

## Changed 2026-12-30 — contracts and bank-verification moved to API keys

- **Contracts** (`/api/v1/contracts` `GET`; `/api/v1/contracts/{id}` `GET`/`PUT`/`DELETE`;
  `/api/v1/contracts/{id}/sign`; `/api/v1/contracts/analyze`; `/api/v1/contracts/generate`) now
  authenticate with an API key through `lib/contracts/api-auth.ts` (`resolveContractAuth`):
  `/api/v1/*` is API-key only, `/api/contracts/*` keeps the NextAuth session (same handlers).
  `contracts:write` is granted by AGENTE, CONJUNTO and CONJUNTO_450 (top tiers carry `*`).
  Before this, a `pk_live_…` key got `401` on these routes.
  - OpenAPI now documents `PUT` and `DELETE` for `/api/v1/contracts/{id}` → **42 paths,
    47 operations**.
  - Tests: 8 cases on the `/api/v1/contracts*` auth wrapper (401 no key, 403 missing scope,
    429 rate limit, session branch unchanged).
- **`POST /api/v1/bank-verification`** now requires an API key explicitly: `checkV1Api` still
  classifies anonymous callers as the public FREE tier, so the handler returns
  `401 INVALID_API_KEY` before touching Prometeo. Closes the previously reported keyless `500`.
- **Webhooks** (earlier the same day): `/api/v1/webhooks/endpoints` (`GET`, `POST`),
  `/api/v1/webhooks/endpoints/{id}` (`DELETE`), `/api/v1/webhooks/endpoints/{id}/test` (`POST`)
  now authenticate with an API key + scope `webhooks:manage` (per-tier rate limit: FREE 10 /
  AGENTE 30 / CONJUNTO 60 / ENTERPRISE 200). The web app keeps using `/api/webhooks/endpoints*`
  (session); both surfaces share the same handlers (ownership by `userId`, SSRF guard on URLs,
  HMAC secret shown once). OpenAPI documents the 3 paths; tests: 12 cases.

## Known gaps (priority order)

1. **Contract handlers were session-only** — fixed **2026-12-30** (`resolveContractAuth`).
2. **`POST /api/v1/bank-verification` keyless 500** — fixed **2026-12-30**: anonymous calls now
   get `401 INVALID_API_KEY` before any Prometeo call.
3. **OpenAPI drift** — legal corpus, `GET /visits`, the 3 webhook paths and contracts
   `PUT`/`DELETE` are documented as of this audit. Remaining: the 2 session-only blog-share ops
   stay out of the public spec on purpose.
4. **Store naming**: the `/api/health` payload has a `store` check that still probes legacy
   Upstash-style env vars; the ledger and c402 challenges live in Postgres (`c402_challenges`,
   `credit_ledger`). Health reads `not_configured` for that check when the legacy vars are absent —
   cosmetic, not a failure, but the field name is misleading.

## Verified / not verified

- Counts and auth mechanisms: **read from the route table and handlers** on 2026-12-30.
- Contracts auth unit tests (8) and webhook v1 route tests (12) pass with mocked auth/prisma —
  **not called live** (site paused).
- Live behaviour: **not re-verified** — deployment paused since 2026-12-25. Last probe 2026-12-19
  (public GETs `200`; keyed routes `401` without a key; `/api/health` healthy).
