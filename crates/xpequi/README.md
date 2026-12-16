# xpequi — Rust SDK

Async Rust client for the [Pequi API](https://xpequi.xyz) — Colombian real
estate data: properties, neighborhoods, price benchmarks, geocoding,
financial indicators (UVR/IPC), mortgage rates, and residential complexes.

- Auth: `Authorization: Bearer <api_key>` (same header as the TypeScript and Python SDKs)
- Default base URL: `https://xpequi.xyz` (endpoint paths use `/api/v1/...`)
- TLS via `rustls` (`reqwest` with `rustls-tls`, no OpenSSL); JSON via `serde`
- Typed models tolerate unknown fields and `null` values

## Install

The crate lives in `crates/xpequi` and is not yet published to crates.io. Use a
path dependency from a checkout of this repository:

```toml
[dependencies]
xpequi = { path = "../xpequi-api/crates/xpequi" }
tokio = { version = "1", features = ["macros", "rt"] }
```

## Quickstart

```rust
use xpequi::{Client, PropertyQuery};

#[tokio::main]
async fn main() -> Result<(), xpequi::Error> {
    let client = Client::new("pequi_xxx")?;
    let query = PropertyQuery { city: Some("ibague".into()), limit: Some(5), ..Default::default() };
    let properties = client.list_properties(&query).await?;
    println!("{} properties", properties.len());
    Ok(())
}
```

Get an API key at [xpequi.xyz/developers](https://xpequi.xyz/developers). The
client always sends the Bearer header; an empty API key is rejected at
construction with `Error::Config`.

## Configuration

```rust
use std::time::Duration;
use xpequi::Client;

let client = Client::with_base_url("https://xpequi.xyz", "pequi_xxx")?;

let client = Client::builder()
    .api_key("pequi_xxx")
    .base_url("https://xpequi.xyz")
    .timeout(Duration::from_secs(10))
    .build()?;
```

`with_base_url` accepts either an origin (`https://xpequi.xyz`) or a base that
already ends in `/api/v1`. You can also inject a preconfigured
`reqwest::Client` with `ClientBuilder::http_client` (do not combine it with
`timeout`; configure the timeout on your client instead). The default timeout
is 30 seconds.

## Endpoints covered

Only documented endpoints from this repository's README and
[`docs/api/openapi.yaml`](../../docs/api/openapi.yaml) are wrapped.

| Method | Endpoint | Rust method |
|--------|----------|-------------|
| `GET` | `/api/health` | `health() -> HealthResponse` |
| `GET` | `/api/v1/properties` | `list_properties(&PropertyQuery) -> Vec<Property>` |
| `GET` | `/api/v1/properties` (search alias) | `search_properties(&PropertyQuery) -> Vec<Property>` |
| `GET` | `/api/v1/barrios` | `list_barrios(Option<&str>) -> Vec<Barrio>` |
| `GET` | `/api/v1/benchmarks` | `list_benchmarks(&BenchmarkQuery) -> Vec<Benchmark>` |
| `GET` | `/api/v1/geocode` | `geocode(&str) -> Option<GeocodeResult>` |
| `GET` | `/api/v1/uvr` | `get_uvr() -> Uvr` |
| `GET` | `/api/v1/ipc` | `get_ipc() -> Ipc` |
| `GET` | `/api/v1/mortgage-rates` | `list_mortgage_rates(&MortgageRateQuery) -> Vec<MortgageRate>` |
| `GET` | `/api/v1/complexes` | `list_complexes() -> Vec<Complex>` |
| `GET` | `/api/v1/complexes/{slug}` | `get_complex(&str) -> Complex` |
| `GET` | `/api/v1/complexes/{slug}/units` | `list_complex_units(&str) -> Vec<BuildingUnit>` |
| `GET` | `/api/v1/credits` | `get_credits() -> CreditBalance` |

Not included yet: the documented spec has no `GET /api/v1/properties/{id}` and
no `/cities` route, so the crate exposes property search (`list_properties` /
`search_properties`) and neighborhood listing (`list_barrios`) instead. Write
endpoints (contracts, payments, AVM, chat, upload, webhooks, monitoring) are
not wrapped yet.

## Errors

```rust
use xpequi::Error;

match client.get_uvr().await {
    Ok(uvr) => println!("{uvr:?}"),
    Err(Error::Api { status, message, body }) => {
        eprintln!("API {status}: {message} ({body})");
    }
    Err(other) => eprintln!("{other}"),
}
```

`Error` implements `Display` and `std::error::Error` and has four variants:
`Api { status, message, body }` for non-2xx responses, `Http(reqwest::Error)`,
`Json(serde_json::Error)`, and `Config(String)`.

## Tests

```bash
cd crates/xpequi
cargo build
cargo test
```

Tests use `httpmock` against an in-process mock server; no test performs a live
network request.

## License

MIT — see the repository [`LICENSE`](../../LICENSE).
