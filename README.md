<p align="center">
  <a href="https://xpequi.xyz">
    <img src="https://xpequi.xyz/pequi-logo.svg" alt="Pequi" width="100" />
  </a>
</p>

<h1 align="center">
  <a href="https://github.com/MCPVOT/xpequi-api">
    <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=28&duration=3000&pause=1000&color=00E5FF&center=true&vCenter=true&multiline=false&repeat=true&width=500&height=50&lines=Pequi+API;Colombia's+First+Real+Estate+Data+API;c402+Protocol+%7C+Open+Finance+%7C+44+paths+%C2%B7+49+operations" alt="Typing SVG" />
  </a>
</p>

<p align="center">
  <em>Colombia's First Real Estate Data API</em><br />
  <em>API publica de datos inmobiliarios — Ibague (64 barrios) + Bogota (212 barrios)</em><br />
  <a href="https://xpequi.xyz/blog/open-finance-decreto-0368"><strong>Open Finance · Decreto 0368</strong></a>
</p>

<p align="center">
  <a href="https://xpequi.xyz/developers"><strong>Developer portal</strong></a> ·
  <a href="https://xpequi.xyz/developers/api-ref"><strong>API reference (Swagger)</strong></a> ·
  <a href="https://xpequi.xyz/spec/openapi.yaml"><strong>OpenAPI 3 spec (live)</strong></a> ·
  <a href="https://xpequi.xyz/developers/agents"><strong>Agents &amp; MCP</strong></a> ·
  <a href="https://xpequi.xyz/llms.txt"><strong>llms.txt</strong></a> ·
  <a href="https://xpequi.xyz/api/health"><strong>Status</strong></a>
</p>

<p align="center">
  <a href="https://xpequi.xyz"><img src="https://img.shields.io/badge/xpequi.xyz-00e5ff?style=flat-square&logo=vercel&logoColor=white" alt="Website" /></a>
  <a href="https://github.com/MCPVOT/xpequi-api/tree/main/packages/api-client"><img src="https://img.shields.io/badge/TypeScript_SDK-pequi--api--client-3178c6?style=flat-square&logo=typescript&logoColor=white" alt="TypeScript SDK" /></a>
  <a href="https://pypi.org/project/pequi-api-client/"><img src="https://img.shields.io/badge/Python_SDK-pequi--api--client-3776ab?style=flat-square&logo=python&logoColor=white" alt="PyPI" /></a>
  <a href="https://github.com/MCPVOT/xpequi-api/tree/main/packages/mcp-server"><img src="https://img.shields.io/badge/MCP_Server-pequi--mcp--server-7b2d8e?style=flat-square&logo=modelcontextprotocol&logoColor=white" alt="MCP Server" /></a>
  <br />
  <img src="https://img.shields.io/badge/license-MIT-00ff88?style=flat-square&labelColor=0d1117" alt="License" />
  <img src="https://img.shields.io/badge/Status-Live-00ff88?style=flat-square&labelColor=0d1117" alt="Status" />
  <img src="https://img.shields.io/badge/Chain-Base-0052FF?style=flat-square&logo=base&labelColor=0d1117" alt="Base" />
  <img src="https://img.shields.io/badge/c402-HTTP_402_Payment-00ff88?style=flat-square&labelColor=0d1117" alt="c402" />
  <img src="https://img.shields.io/badge/Open_Finance-Decreto_0368-ff7700?style=flat-square&labelColor=0d1117" alt="Open Finance" />
  <img src="https://img.shields.io/badge/Ibague-64_barrios-00e5ff?style=flat-square&labelColor=0d1117" alt="Ibagué" />
  <img src="https://img.shields.io/badge/Bogota-212_barrios-00e5ff?style=flat-square&labelColor=0d1117" alt="Bogotá" />
  <img src="https://img.shields.io/badge/API-33_operations-00ff88?style=flat-square&labelColor=0d1117" alt="Endpoints" />
</p>

---

## Table of Contents

- [What it is](#what-it-is)
- [Architecture](#architecture)
- [Endpoints overview](#endpoints-overview)
- [c402 monetization](#c402-monetization)
- [SDKs](#sdks)
- [Quickstart](#quickstart)
- [API reference](#api-reference)
- [MCP server](#mcp-server)
- [AI agent integration](#ai-agent-integration)
- [Docs & links](#docs--links)
- [License](#license)

---

## What it is

Colombia's first public real estate data API — built on **Open Finance (Decreto 0368)**. Search properties, query neighborhoods with estratos, get reference prices per m², valuate properties with AVM, and access live financial indicators (UVR/IPC) from Banco de la Republica.

**42 public paths · 47 operations** in [`docs/api/openapi.yaml`](docs/api/openapi.yaml) (mirrored from the app's canonical spec on 2026-12-30, version `1.22.0-1230`). The app serves **44 `/api/v1` paths · 49 operations**; the only operations the OpenAPI file does not cover are the 2 session-only blog-share routes — the full matrix is in [`docs/API-AUTH-AUDIT.md`](docs/API-AUTH-AUDIT.md).

**Live status.** Last live probe: **2026-12-19** — public GET routes answered `200` without a key, keyed routes `401` without one, and `/api/health` reported `healthy` (database, store, ai, payments, crm). Since **2026-12-25** the Vercel Hobby deployment is paused (`HTTP 402 · DEPLOYMENT_DISABLED`), so no live probe is possible until it is unpaused; the surface numbers above are counted from the app's route table, not from a live probe. One gap from the 2026-12-19 probe still open: `POST /api/v1/bank-verification` answered `500` before its auth check when called keyless.

| Capability | Endpoints | Auth |
|------------|-----------|------|
| Properties & neighborhoods (276 barrios, 2 cities) | `GET /api/v1/properties` `GET /api/v1/barrios` | Free |
| Price benchmarks & AVM valuation | `GET /api/v1/benchmarks` `POST /api/v1/avm` `POST /api/v1/avm/bulk` | Free/Key |
| Live UVR, IPC, Ley 820 rent adjustment | `GET /api/v1/uvr` `GET /api/v1/ipc` `POST /api/v1/rent-increase` | Free |
| Bogotá UPZ (117) & cadastral valuation | `GET /api/v1/bogota/upz` `GET /api/v1/bogota/cadastral` | Free |
| Mortgage rates (34 products, 10 banks) | `GET /api/v1/mortgage-rates` | Free |
| Geocoding (address → coordinates) | `GET /api/v1/geocode` | Free |
| Contract generation & Wompi payments | `POST /api/v1/contracts` `POST /api/v1/payments` | API Key |
| Legal corpus (Ley 820/2003 · Ley 675/2001): search, verbatim article, cited answer, calculators | `GET /api/v1/legal/search` `GET /api/v1/legal/article/{law}/{number}` `POST /api/v1/legal/ask` `POST /api/v1/legal/calc` | API Key (`legal:read` · `legal:ask`) |
| Bank verification (Prometeo Open Finance) | `POST /api/v1/bank-verification` | API Key |
| AI chat with streaming SSE | `POST /api/v1/chat` | API Key |
| Prepaid credits (c402) & subscriptions | `GET /api/v1/credits` `POST /api/v1/credits/purchase` `POST /api/v1/subscriptions/api-checkout` | API Key |
| Complexes (Ley 675/2001) | `GET /api/v1/complexes` `GET /api/v1/complexes/{slug}` `GET /api/v1/complexes/{slug}/units` | Free |
| Schedule visits | `POST /api/v1/visits` | API Key |
| Upload files | `POST /api/v1/upload` | API Key |
| Monitoring & usage | `GET /api/v1/monitoring/*` (latency, errors, uptime, usage) | API Key |
| **c402 monetization** — HTTP 402 Payment Required | `GET /api/v1/credits` `POST /api/v1/credits/purchase` | API Key |
| Webhook endpoints (HMAC-SHA256) | `GET/POST /api/v1/webhooks/endpoints` `DELETE /api/v1/webhooks/endpoints/{id}` `POST /api/v1/webhooks/endpoints/{id}/test` | API Key · `webhooks:manage` |

---

## Architecture

<p align="center"><img src="./assets/flow.svg" alt="Pequi API: clients → Next.js 16 edge (API key + scope, FREE quota, c402 gate) → API surface (44 paths · 49 operations) → Neon PostgreSQL 17, Postgres c402 store (c402_challenges), BanRep, IGAC, Superfinanciera, Wompi, Prometeo. Below it the c402 payment loop: 402 challenge → Wompi checkout → webhook verify → credits → retry." width="100%"></p>

The top row is the request path: four clients reach the edge, the edge authorises and rate-limits, the API surface answers from Neon or a provider. The bottom row is what happens when the FREE tier is exhausted — a `402` challenge, a Wompi checkout in COP, a verified webhook, credits on Neon, and the same call retried with an API key.

## Endpoints overview

All endpoints live under `https://xpequi.xyz/api/v1/`. Full request/response schemas: [`docs/api/openapi.yaml`](docs/api/openapi.yaml) (OpenAPI 3.0.3, importable into Postman).

### Properties & Neighborhoods

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/properties` | Search properties with filters (city, type, price, bedrooms, estrato) | — |
| `GET` | `/api/v1/barrios` | 64 barrios Ibagué · 212 barrios Bogotá with estrato and GIS | — |
| `GET` | `/api/v1/benchmarks` | Reference prices per m² by neighborhood and type | — |
| `GET` | `/api/v1/geocode` | Address → coordinates (OpenStreetMap Nominatim) | — |
| `POST` | `/api/v1/avm` | Automated valuation with comparable properties | — |
| `POST` | `/api/v1/avm/bulk` | Batch AVM (up to 100 properties, idempotency-supported) | — |

### Financial Indicators

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/uvr` | Current UVR — Banco de la República (live via MCP) | — |
| `GET` | `/api/v1/ipc` | Annual IPC inflation — for Ley 820 rent adjustments | — |
| `POST` | `/api/v1/rent-increase` | Calculate legal rent increase per Ley 820 | — |
| `GET` | `/api/v1/mortgage-rates` | 34 mortgage products from 10 Colombian banks | — |

### Bogotá

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/bogota/upz` | Bogotá UPZ units (117) — land use, TransMilenio | — |
| `GET` | `/api/v1/bogota/cadastral` | IGAC cadastral reference values by localidad + estrato | — |

### Contracts & Payments

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/contracts` | List generated contracts | API Key · `contracts:write` |
| `POST` | `/api/v1/contracts` | Generate Ley 820 rental contract | API Key · `contracts:write` |
| `GET` | `/api/v1/contracts/{id}` | Retrieve a generated contract | API Key · `contracts:write` |
| `PUT` | `/api/v1/contracts/{id}` | Update a draft contract (or cancel while unsigned) | API Key · `contracts:write` |
| `DELETE` | `/api/v1/contracts/{id}` | Delete a contract | API Key · `contracts:write` |
| `POST` | `/api/v1/contracts/{id}/sign` | Sign a generated contract | API Key · `contracts:write` |
| `POST` | `/api/v1/contracts/analyze` | Analyse a PDF/TXT contract for Ley 820 compliance | API Key · `contracts:write` |
| `POST` | `/api/v1/contracts/generate` | Generate a full Ley 820 contract | API Key · `contracts:write` |
| `GET` | `/api/v1/contracts/templates` | Static template catalogue | — |
| `POST` | `/api/v1/payments` | Create Wompi payment (PSE, Nequi, Daviplata, card) | API Key |
| `GET` | `/api/v1/payments/{id}` | Check payment status | API Key |

> Contract routes under `/api/v1/contracts*` require an API key since 2026-12-30: writes (`POST`/`PUT`/`DELETE`, sign, analyze, generate) need `contracts:write`; reads accept `contracts:read` or `contracts:write`. Same-tier rate limits apply (FREE 10 / AGENTE 30 / CONJUNTO 60 / CONJUNTO_450 100 / CONSTRUCTORA 200 / ENTERPRISE 200). `GET /api/v1/contracts/templates` is public. The web-app copies of these handlers under `/api/contracts/*` keep the NextAuth session — see [`docs/API-AUTH-AUDIT.md`](docs/API-AUTH-AUDIT.md).

### Complexes (Conjuntos Residenciales)

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/complexes` | List residential complexes | — |
| `GET` | `/api/v1/complexes/{slug}` | Complex details (amenities, units, images) | — |
| `GET` | `/api/v1/complexes/{slug}/units` | Individual units within a complex | — |

### Legal (corpus Ley 820/2003 · Ley 675/2001)

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/legal/search` | Search the legal corpus (BM25 + synonyms; `q`, `law`, `limit`) | API Key · `legal:read` |
| `GET` | `/api/v1/legal/article/{law}/{number}` | One article, verbatim, with citation, vigencia and source URL | API Key · `legal:read` |
| `POST` | `/api/v1/legal/ask` | Cited answer or explicit abstention (`abstain` + `reason`) — deterministic, no LLM | API Key · `legal:ask` |
| `POST` | `/api/v1/legal/calc` | Calculators: `rent_increase` · `canon_cap` · `uvr` · `closing_costs` (live IPC/UVR) | API Key · `legal:read` |

### AI & Communication

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `POST` | `/api/v1/chat` | AI real estate assistant (streaming SSE) | API Key |
| `GET` | `/api/v1/visits` | List the caller's visits (optional `propertyId`) | API Key · `visits:read` |
| `POST` | `/api/v1/visits` | Schedule property visit | API Key · `visits:write` |
| `POST` | `/api/v1/upload` | Upload files (max 5MB, images/docs) | API Key |
| `POST` | `/api/v1/bank-verification` | Verify Colombian bank accounts (Prometeo Open Finance) | API Key |

### c402 Monetization

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/credits` | Prepaid credit balance and pack pricing | — |
| `POST` | `/api/v1/credits/purchase` | Buy credit pack via Wompi | API Key |
| `POST` | `/api/v1/subscriptions/api-checkout` | Monthly subscription (AGENTE/CONJUNTO) | API Key |

### Monitoring

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `GET` | `/api/v1/monitoring/usage` | Hourly call count, credits remaining, current tier | API Key |
| `GET` | `/api/v1/monitoring/latency` | P50/P95/P99 latency per endpoint | API Key |
| `GET` | `/api/v1/monitoring/errors` | 4xx/5xx breakdown per endpoint | API Key |
| `GET` | `/api/v1/monitoring/uptime` | API availability over window | API Key |

### Webhooks

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `POST` | `/api/v1/webhooks/endpoints` | Create webhook (HMAC-SHA256 signed; secret shown once) | API Key · `webhooks:manage` |
| `GET` | `/api/v1/webhooks/endpoints` | List registered webhooks | API Key · `webhooks:manage` |
| `DELETE` | `/api/v1/webhooks/endpoints/{id}` | Unregister webhook | API Key · `webhooks:manage` |
| `POST` | `/api/v1/webhooks/endpoints/{id}/test` | Test webhook delivery | API Key · `webhooks:manage` |

> Webhooks accept API keys (`webhooks:manage`, included in AGENTE/CONJUNTO/ENTERPRISE tiers) since 2026-12-30; the web app session keeps working on `/api/webhooks/endpoints*`.

### Blog share

| Method | Endpoint | Description | Auth |
|--------|----------|-------------|------|
| `POST` | `/api/v1/blog-share/claim` | Claim a blog-share reward | User session |
| `GET` | `/api/v1/blog-share/stats` | Your share statistics | User session |

---

## c402 monetization

Pequi implements the **c402 Protocol** — a Colombian-first HTTP 402 Payment Required pattern for API monetization, payments via Wompi in COP (no crypto, no wallets).

### Rate limits & tiers

| Tier | Price | Limits | Buy |
|------|-------|--------|-----|
| **FREE** | $0/mes | 30 req/min · 150 req/day | — |
| **PREPAGO (c402)** | Desde $2,500 COP | 50/200/1000 prepaid calls | [`/precios`](https://xpequi.xyz/precios) |
| **AGENTE API** | $30K COP/mes | 100 req/min · 1,000 req/day | [`/precios`](https://xpequi.xyz/precios) |
| **CONJUNTO API** | $150K COP/mes | 300 req/min · 5,000 req/day | [`/precios`](https://xpequi.xyz/precios) |
| **ENTERPRISE** | Custom | Custom | [Contacto](mailto:contact@xpequi.xyz) |

### How it works

1. **FREE tier** gets 30 req/min, 150 req/day — no API key needed for GET endpoints
2. When exceeded → `HTTP 402 Payment Required` with `X-402-Challenge` header
3. The challenge contains a Wompi checkout URL (PSE, Nequi, Daviplata, credit card)
4. After payment, credits auto-activate — retry with your API key

**Security model:** SHA-256 webhook verification · UUID v4 single-use nonces · **Postgres-transactional credit deduction** (`credit_ledger` + append-only `credit_transactions`, conditional `UPDATE … WHERE balance > 0`) · 24h idempotency guard · **Zero crypto** (no blockchain, no wallets, no RSA)

**Buy without an API key:**

1. Go to [`/precios`](https://xpequi.xyz/precios)
2. Click "COMPRAR →" on your tier
3. Sign in with your Pequi account (self-hosted auth — email and password; Clerk was removed in June 2026)
4. Pay via Wompi — credits/tier activate automatically

```json
{
  "error": "payment_required",
  "message": "Has excedido tu límite gratuito. Paga por más llamadas API.",
  "code": "PAYMENT_REQUIRED",
  "recoverable": true,
  "suggestedAction": "Compra créditos prepago o suscríbete en https://xpequi.xyz/precios",
  "c402": {
    "nonce": "550e8400-...",
    "amount": 2500,
    "currency": "COP",
    "calls": 50,
    "paymentUrl": "https://checkout.wompi.co/p/?",
    "expiresAt": "2026-05-15T22:00:00Z"
  }
}
```

Full protocol details: [c402 — pagos agénticos sin crypto](https://xpequi.xyz/blog/c402-pagos-ia-colombia)

---

## SDKs

> **Publishing status — verified 2026-12-19.** Only the Python package is on a public registry, and
> it is behind: PyPI holds `0.1.0` while this repository is `0.3.2`. `pequi-api-client`,
> `pequi-mcp-server`, `pequi-opencode-plugin` and `@pequi/api-client` are **not published to npm**
> (all four return 404); the JSR, GHCR and crates.io artefacts do not resolve either. Install from
> this repository until the releases are published — every command below that says `npx` or
> `npm install` fails today. Versions in the tree: api-client `0.3.2`, mcp-server `0.4.0`,
> python-sdk `0.3.2`, `crates/xpequi` `0.1.0`.

| Package | Install | Description | Status |
|---------|---------|-------------|--------|
| **TypeScript SDK** `0.3.2` | from this repo: `packages/api-client` (`npm run build`) | 34 methods · full type safety · every endpoint | <img src="https://img.shields.io/badge/Unpublished-e8a33d?style=flat-square&labelColor=0d1117" /> |
| **Python SDK** `0.3.2` | `pip install ./packages/python-sdk` | 16 sub-APIs · fluent interface · minimal deps | <img src="https://img.shields.io/badge/PyPI-3776ab?style=flat-square&labelColor=0d1117" /> |
| **Rust SDK** | from this repo: [`crates/xpequi`](crates/xpequi/README.md) (`cargo build`) | Typed async client · models · Bearer auth | <img src="https://img.shields.io/badge/Unpublished-e8a33d?style=flat-square&labelColor=0d1117" /> |
| **MCP Server** `0.4.0` | from this repo: `packages/mcp-server` (`npm run build && node dist/index.js`) | 10 tools · protocol 2025-11-25 · Claude Desktop, Cursor, Copilot | <img src="https://img.shields.io/badge/Unpublished-e8a33d?style=flat-square&labelColor=0d1117" /> |
| **OpenClaw Plugin** | `packages/openclaw-plugin/` | Hermes agent gateway (archived — OpenClaw removed from stack May 2026) | <img src="https://img.shields.io/badge/Archived-888?style=flat-square&labelColor=0d1117" /> |
| **Ollama Tool** | `packages/ollama-tool/` | Local LLM property search via Ollama | <img src="https://img.shields.io/badge/Tool-00e5ff?style=flat-square&labelColor=0d1117" /> |
| **OpenCode Plugin** | `opencode plugin install pequi-opencode-plugin` | Agent plugin for OpenCode | <img src="https://img.shields.io/badge/Plugin-00e5ff?style=flat-square&labelColor=0d1117" /> |

### TypeScript SDK

Full type safety with 34 methods covering every API endpoint. Build from the repository:

```bash
cd packages/api-client && npm run build
# then import from the local path, or npm link the package
```

```typescript
import { PequiClient, PequiApiError } from 'pequi-api-client'

const client = new PequiClient({ apiKey: process.env.PEQUI_API_KEY! })

// ── Search properties ──────────────────────────────────────
const properties = await client.searchProperties({
  city: 'ibague',
  tipo: 'apartamento',
  barrio: 'centro',
  minPrice: 100_000_000,
  maxPrice: 500_000_000,
  limit: 10,
})

// ── Neighborhood data ──────────────────────────────────────
const barrios = await client.getBarrios('bogota')

// ── Price benchmarks ───────────────────────────────────────
const benchmarks = await client.getBenchmarks({
  barrio: 'centro',
  tipo: 'apartamento',
})

// ── Geocoding ──────────────────────────────────────────────
const coords = await client.geocode('Calle 10 #3-15, Ibagué')

// ── AVM (Automated Valuation) ──────────────────────────────
const avm = await client.getAVM({
  area: 80,
  bedrooms: 3,
  bathrooms: 2,
  propertyType: 'APARTMENT',
  barrio: 'centro',
  city: 'ibague',
})

// ── Financial indicators ───────────────────────────────────
const uvr = await client.getUVR()
const ipc = await client.getIPC()
const rentIncrease = await client.calculateRentIncrease({
  currentRent: 1_200_000,
  startDate: '2025-05-01',
  months: 12,
})

// ── Contracts (Ley 820) ────────────────────────────────────
const contract = await client.generateContract({
  landlordName: 'María García',
  landlordCedula: '123456789',
  tenantName: 'Juan Pérez',
  tenantCedula: '987654321',
  propertyAddress: 'Calle 10 #3-15, Ibagué',
  rentAmount: 1_200_000,
  startDate: '2026-06-01',
  endDate: '2028-05-31',
})

// ── c402 Credits & Subscriptions ───────────────────────────
const balance = await client.getCredits()
const checkout = await client.purchaseCredits(200)     // 200 calls
const sub = await client.getSubscriptionCheckout('AGENTE') // $30K/mo

// ── Payments ───────────────────────────────────────────────
const payment = await client.createPayment({
  userId: 'user_xxx',
  amount: 1200000,
  paymentType: 'RENT',
})

// ── Monitoring ─────────────────────────────────────────────
const usage = await client.getUsage()
const latency = await client.getLatency('p95')
const errors = await client.getErrors()
const uptime = await client.getUptime('24h')

// ── Error handling ─────────────────────────────────────────
try {
  const props = await client.searchProperties({ city: 'invalid' })
} catch (err) {
  if (err instanceof PequiApiError) {
    switch (err.code) {
      case 'RATE_LIMIT_EXCEEDED':
      case 'PAYMENT_REQUIRED':
        console.log(`⏳ Wait ${err.retryAfter}s or buy credits`)
        break
      case 'INVALID_API_KEY':
        console.log('🔑 Get a key at https://xpequi.xyz/developers')
        break
      default:
        console.log(`❌ ${err.code}: ${err.message}`)
    }
  }
}
```

### Python SDK

Fluent sub-API design. Minimal dependencies (`urllib3`, `python-dateutil`, `certifi`):

> **Version skew — verified 2026-11-17.** `pip install pequi-api-client` currently installs **0.1.0**,
> while `packages/python-sdk` in this repository is **0.3.2**. The published 0.1.0 exposes 7 sub-APIs and
> **has no `PequiApiError`**, so the example below (written against 0.3.2) will fail on import until 0.3.2
> is published. Install from the repository for the current API:
>
> ```bash
> pip install ./packages/python-sdk
> ```

```bash
pip install pequi-api-client
```

```python
from pequi_api_client import PequiClient, PequiApiError

client = PequiClient(api_key="pk_live_...")

# Fluent sub-API design — each domain is a property
properties = client.properties.search(city="ibague", limit=5)
barrios = client.barrios.list(city="bogota")
benchmarks = client.benchmarks.list(barrio="centro")
coords = client.geocode.geocode("Calle 10 #3-15, Ibagué")

# Financial indicators
uvr = client.finance.get_uvr()
ipc = client.finance.get_ipc()
increase = client.finance.calculate_rent_increase(
    current_rent=1200000, start_date="2025-05-01"
)

# AVM valuation
avm = client.avm.estimate(
    area=80, bedrooms=3, bathrooms=2,
    property_type="APARTMENT", barrio="centro", city="ibague"
)

# c402 credits
balance = client.credits.balance()
checkout = client.credits.purchase(calls=200)

# Monitoring
usage = client.monitoring.usage()
uptime = client.monitoring.uptime(window="24h")

# Error handling
try:
    client.properties.search(city="invalid")
except PequiApiError as e:
    print(e.status, e.code, e.message)
```

### Installation channels

> Registry channels below do not resolve yet (verified 2026-12-19 — see *Publishing status*). Until they do, build from the repository: `packages/api-client`, `packages/mcp-server`, `packages/python-sdk`, `crates/xpequi`.

#### 1. npm (recommended)
```bash
# SDK
npm install pequi-api-client

# MCP server (Claude, Cursor, Copilot)
node packages/mcp-server/dist/index.js
```

#### 2. JSR
```bash
npx jsr add @pequi/api-client
```

#### 3. Docker (MCP server)
```bash
docker pull ghcr.io/mcpvot/pequi-mcp-server
docker run -p 3100:3100 ghcr.io/mcpvot/pequi-mcp-server
```

#### 4. Direct from GitHub (no registry)
```json
{
  "mcpServers": {
    "pequi": {
      "command": "npx",
      "args": ["github:MCPVOT/xpequi-api/packages/mcp-server"]
    }
  }
}
```

---

## Quickstart

No API key needed for GET endpoints. Three commands, zero setup:

```bash
# Search properties in Bogota
curl https://xpequi.xyz/api/v1/properties?city=bogota&limit=3

# Neighborhoods with estratos
curl https://xpequi.xyz/api/v1/barrios?city=ibague

# Live UVR from Banco de la Republica
curl https://xpequi.xyz/api/v1/uvr

# IPC inflation - Ley 820 rent adjustment
curl https://xpequi.xyz/api/v1/ipc
```

Or with the TypeScript SDK:

```typescript
import { PequiClient } from 'pequi-api-client'

const client = new PequiClient()
const properties = await client.searchProperties({ city: 'bogota', limit: 5 })
```

> **No API key needed** for GET endpoints (properties, barrios, benchmarks, geocode, UVR, IPC, complexes). Only write operations require authentication. [Get your free API key →](https://xpequi.xyz/developers)

---

## API reference

### Authentication

Most public GET endpoints work without authentication. Write endpoints require a Bearer token:

```
Authorization: Bearer pk_liv...f456
```

Get your API key from the [Developer Portal](https://xpequi.xyz/developers). API keys are SHA-256 hashed at rest and scoped to specific tiers.

#### Tier limits by key

| Scope | Without Key | With FREE Key | With AGENTE Key | With CONJUNTO Key |
|-------|-------------|---------------|-----------------|-------------------|
| Properties | ✅ Read | ✅ Read | ✅ Read | ✅ Read |
| Barrios | ✅ Read | ✅ Read | ✅ Read | ✅ Read |
| Contracts | ❌ | ❌ | ✅ Write | ✅ Write |
| Payments | ❌ | ❌ | ❌ | ✅ Write |
| Webhooks | ❌ | ❌ | ✅ CRUD | ✅ CRUD |

### Error handling

All errors return a standardized envelope that both human developers and AI agents can parse deterministically:

```json
{
  "error": "API key inválida.",
  "code": "INVALID_API_KEY",
  "recoverable": false,
  "suggestedAction": "Verifica tu API key en https://xpequi.xyz/developers",
  "retryAfter": null,
  "requestId": "req_a1b2c3d4"
}
```

#### Error codes

| Code | HTTP | Meaning | Recoverable |
|------|------|---------|-------------|
| `INVALID_API_KEY` | 401 | Missing or malformed Bearer token | ❌ |
| `INSUFFICIENT_SCOPE` | 403 | Key doesn't have access to this endpoint | ❌ |
| `NOT_FOUND` | 404 | Resource not found | ❌ |
| `RATE_LIMIT_EXCEEDED` | 429 | Too many requests — check `retryAfter` | ✅ |
| `PAYMENT_REQUIRED` | 402 | FREE tier exceeded — buy credits (see c402) | ✅ |
| `QUOTA_EXCEEDED` | 429 | Daily subscription limit reached | ✅ |
| `BAD_REQUEST` | 400 | Invalid input — check the error message | ❌ |
| `VALIDATION_ERROR` | 422 | Zod schema validation failed | ❌ |
| `INTERNAL_ERROR` | 500 | Server error — contact support | ❌ |
| `SERVICE_UNAVAILABLE` | 503 | Upstream provider down — retry later | ✅ |

**Agent tip:** Use `recoverable` to decide whether to retry. Use `retryAfter` (seconds) for backoff.

### Pagination

Endpoints that return lists support cursor-based pagination:

```bash
curl "https://xpequi.xyz/api/v1/properties?city=ibague&limit=20&page=1"
```

Parameters: `limit` (max 100, default 20), `page` (1-indexed, default 1).

The response includes a `meta` object with pagination info where available.

### Response format

All API responses follow a consistent structure:

```
✅ Success:
{
  "data": { ... },        // The requested resource or list
  "meta": {                // Optional pagination metadata
    "total": 150,
    "page": 1,
    "limit": 20,
    "pages": 8
  }
}

❌ Error:
{
  "error": "Human-readable message",
  "code": "ERROR_CODE",
  "recoverable": true|false,
  "suggestedAction": "What the user should do",
  "retryAfter": 30,        // seconds (only for 429)
  "requestId": "req_abc"   // for support
}
```

---

## MCP server

MCP discovery: `.well-known/mcp` in this repo · [MCP Directory](https://mcp.so) | [Smithery](https://smithery.ai) | [Mintlify](https://mintlify.com)

Add to `claude_desktop_config.json`:

Not on npm yet (see *Publishing status*), so build it and point the client at the built file:

```bash
cd packages/mcp-server && npm run build
```

```json
{
  "mcpServers": {
    "pequi": {
      "command": "node",
      "args": ["/absolute/path/to/xpequi-api/packages/mcp-server/dist/index.js"]
    }
  }
}
```

### Available MCP tools (10)

| Tool | Description |
|------|-------------|
| `search_properties` | Search properties with filters (city, type, price, estrato, bedrooms) |
| `get_barrios` | Get neighborhoods with estrato and GIS coordinates (Ibagué + Bogotá) |
| `get_benchmarks` | Reference prices per m² by neighborhood |
| `geocode` | Geocode Colombian addresses |
| `get_uvr` | Current UVR from Banco de la República |
| `get_ipc` | Annual IPC inflation for Ley 820 adjustments |
| `calculate_rent_increase` | Calculate legal rent increase |
| `get_upzs` | Bogotá UPZ boundaries — 117 units, land use, TransMilenio |
| `get_cadastral_valuation` | IGAC cadastral reference values by localidad+estrato |
| `get_mortgage_rates` | 34 mortgage products from 10 Colombian banks |

---

## AI agent integration

Available inside every major AI assistant and coding agent:

| Agent | How to Connect | Install |
|-------|---------------|---------|
| **Claude Desktop** | MCP Server | `node packages/mcp-server/dist/index.js` |
| **Claude Code** | MCP config | [`docs/claude-code-integration.md`](docs/claude-code-integration.md) |
| **Cursor** | MCP Server | `node packages/mcp-server/dist/index.js` |
| **VS Code Copilot** | MCP Server | `node packages/mcp-server/dist/index.js` |
| **ChatGPT** | Custom GPT Action | [`docs/api/custom-gpt/gpt-action.json`](docs/api/custom-gpt/gpt-action.json) |
| **Perplexity** | MCP Server | `node packages/mcp-server/dist/index.js` |
| **Z.AI (GLM-5.1)** | MCP Server | `npx -y robertcprice/glm-mcp-server` |
| **Qwen 3.6 Plus** | MCP Server | `npx -y @iflow-mcp/gy920-qwen-mcp-tool` |
| **OpenRouter** | MCP Server | `npx -y @stabgan/openrouter-mcp-multimodal` |
| **OpenCode** | Plugin | `opencode plugin install pequi-opencode-plugin` |
| **Ollama** | Custom Tool | [`packages/ollama-tool/pequi_tool.py`](packages/ollama-tool/pequi_tool.py) |
| **OpenClaw** | Gateway Plugin | [`packages/openclaw-plugin/pequi-gateway.js`](packages/openclaw-plugin/pequi-gateway.js) |

All agents use the same `/api/v1/` endpoints. No API key needed for FREE tier (30 req/min).

---

## Development and security

```bash
npm install            # install all workspaces
npm run typecheck      # tsc -b --noEmit
npm test               # MCP server tests
npm run build          # build api-client and mcp-server
npm audit --omit=dev   # must print "found 0 vulnerabilities"
```

Rules this repo keeps:

- **No secrets in the tree.** Configuration comes from the environment. `.env*`
  is never tracked; `git ls-files` must not show one.
- **The production audit is a gate.** Do not cut a release while
  `npm audit --omit=dev` reports a critical or high advisory.
- **Version has one home.** `package.json` and `CHANGELOG.md` must agree. The MCP
  server reads its own `package.json` for the version it reports, so the
  published artifact and the self-report cannot drift.
- **Tool input is bounded.** MCP schemas cap pagination (`limit` ≤ 100) and
  enumerate accepted values. Never accept an unbounded array from an agent.

Report vulnerabilities privately per [`SECURITY.md`](SECURITY.md).

---

## Docs & links

- **OpenAPI Spec:** `docs/api/openapi.yaml` — 42 public paths · 47 operations (legal corpus, webhooks, contracts PUT/DELETE included), full request/response schemas, importable into Postman · hosted live at [xpequi.xyz/spec/openapi.yaml](https://xpequi.xyz/spec/openapi.yaml)
- **API Reference (Swagger UI):** [xpequi.xyz/developers/api-ref](https://xpequi.xyz/developers/api-ref) — try every endpoint in the browser
- **AI Agents Guide:** [xpequi.xyz/developers/agents](https://xpequi.xyz/developers/agents) — MCP setup & best practices
- **Developer Portal:** [xpequi.xyz/developers](https://xpequi.xyz/developers) — API keys, usage, monitoring, runnable examples
- **AI / LLM index:** [xpequi.xyz/llms.txt](https://xpequi.xyz/llms.txt) — who Pequi serves, data caveats, citation format · [llms-full.txt](https://xpequi.xyz/llms-full.txt)
- **Claude Code Integration:** [`docs/claude-code-integration.md`](docs/claude-code-integration.md)
- **Email:** [mcpvot@gmail.com](mailto:mcpvot@gmail.com)
- **Blog:** [xpequi.xyz/blog](https://xpequi.xyz/blog) — Ley 820 guides, Open Finance, c402 protocol
- **Status:** [xpequi.xyz/api/health](https://xpequi.xyz/api/health) — Live API status
- **Changelog:** [`CHANGELOG.md`](CHANGELOG.md)
- **Security:** [`SECURITY.md`](SECURITY.md)

---

## License

MIT © Pequi — Built for Colombia's real estate ecosystem 🇨🇴
