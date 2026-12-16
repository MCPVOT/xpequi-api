//! # xpequi
//!
//! Async Rust SDK for the [Pequi API](https://xpequi.xyz) — Colombian real
//! estate data: properties, neighborhoods, price benchmarks, geocoding,
//! financial indicators (UVR/IPC), mortgage rates, and residential complexes.
//!
//! Requests authenticate with `Authorization: Bearer <api_key>`, matching the
//! TypeScript and Python SDKs. The default base URL is `https://xpequi.xyz`;
//! endpoint paths are prefixed with `/api/v1`.
//!
//! ```no_run
//! use xpequi::{Client, PropertyQuery};
//!
//! # async fn demo() -> Result<(), xpequi::Error> {
//! let client = Client::new("pequi_xxx")?;
//! let query = PropertyQuery {
//!     city: Some("ibague".into()),
//!     limit: Some(5),
//!     ..Default::default()
//! };
//! let properties = client.list_properties(&query).await?;
//! println!("{} properties", properties.len());
//! # Ok(())
//! # }
//! ```

mod client;
mod error;
mod models;

#[cfg(test)]
mod tests;

pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL};
pub use error::Error;
pub use models::{
    Barrio, Benchmark, BenchmarkQuery, BuildingUnit, Complex, Coordinates, CreditBalance,
    CreditPack, Estrato, GeocodeResult, HealthResponse, Ipc, MortgageRate, MortgageRateQuery,
    Property, PropertyQuery, Uvr,
};
