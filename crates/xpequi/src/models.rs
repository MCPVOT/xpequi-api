//! Typed request parameters and response models for the documented Pequi API.
//!
//! Models use `#[serde(rename_all = "camelCase")]` to match the API JSON.
//! Optional fields tolerate missing or `null` values, and serde ignores
//! unknown fields so new API fields do not break deserialization.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

// ─── Query parameters ──────────────────────────────────────────────

/// Filters for `GET /api/v1/properties`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct PropertyQuery {
    /// City slug (`ibague` or `bogota`; API defaults to `ibague`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Property type (`APARTMENT`, `HOUSE`, `COMMERCIAL`, `LAND`, `FARM`, `ROOM`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tipo: Option<String>,
    /// Listing operation (`venta` or `arriendo`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operacion: Option<String>,
    /// Neighborhood name (partial match).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barrio: Option<String>,
    /// Minimum sale price in COP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precio_min: Option<i64>,
    /// Maximum sale price in COP.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub precio_max: Option<i64>,
    /// Minimum number of bedrooms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cuartos: Option<u32>,
    /// Minimum number of bathrooms.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub banos: Option<u32>,
    /// Socioeconomic stratum (1–6).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub estrato: Option<u8>,
    /// Results per page (API default 20, max 100).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// 1-indexed page number.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

/// Filters for `GET /api/v1/benchmarks`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct BenchmarkQuery {
    /// Neighborhood name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub barrio: Option<String>,
    /// Property type (`apartamento`, `casa`, `local`, `lote`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tipo: Option<String>,
    /// City slug (`ibague` or `bogota`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
}

/// Filters for `GET /api/v1/mortgage-rates`.
#[derive(Debug, Clone, Default, Serialize)]
pub struct MortgageRateQuery {
    /// Bank name.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bank: Option<String>,
    /// Product type (`vivienda_nueva`, `vivienda_usada`, `vis`, `remodelacion`, `lote`, `leasing`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub product: Option<String>,
    /// Loan amount used by the payment calculator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
    /// Loan term in years used by the payment calculator.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub term: Option<u32>,
}

// ─── Shared models ─────────────────────────────────────────────────

/// A property listing summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Property {
    pub id: String,
    pub name: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub department: Option<String>,
    #[serde(alias = "property_type")]
    pub property_type: Option<String>,
    #[serde(alias = "listing_type")]
    pub listing_type: Option<String>,
    pub bedrooms: Option<i32>,
    pub bathrooms: Option<i32>,
    pub area: Option<f64>,
    #[serde(alias = "monthly_rent")]
    pub monthly_rent: Option<f64>,
    #[serde(alias = "sale_price")]
    pub sale_price: Option<f64>,
    pub description: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[serde(default)]
    pub images: Vec<String>,
    pub estrato: Option<i32>,
    #[serde(alias = "created_at")]
    pub created_at: Option<String>,
}

/// Socioeconomic stratum; the API usually returns one integer, but some
/// neighborhood records carry a range as an array.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Estrato {
    Single(i32),
    Multiple(Vec<i32>),
}

/// Coordinates for a neighborhood.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Coordinates {
    pub lat: Option<f64>,
    pub lng: Option<f64>,
}

/// A neighborhood (barrio) with stratum and location data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Barrio {
    pub id: String,
    pub name: Option<String>,
    pub estrato: Option<Estrato>,
    pub coordinates: Option<Coordinates>,
    pub location: Option<String>,
    pub description: Option<String>,
    pub locality: Option<String>,
    pub upz: Option<String>,
}

/// Reference price per square meter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Benchmark {
    pub barrio: Option<String>,
    pub tipo: Option<String>,
    #[serde(rename = "precioPromedioM2", alias = "precio_promedio_m2")]
    pub precio_promedio_m2: Option<f64>,
    #[serde(rename = "precioMinM2", alias = "precio_min_m2")]
    pub precio_min_m2: Option<f64>,
    #[serde(rename = "precioMaxM2", alias = "precio_max_m2")]
    pub precio_max_m2: Option<f64>,
    pub muestras: Option<i32>,
    pub estrato: Option<i32>,
    pub source: Option<String>,
}

/// Address geocoding result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeocodeResult {
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    #[serde(alias = "display_name")]
    pub display_name: Option<String>,
    #[serde(alias = "osm_type")]
    pub osm_type: Option<String>,
}

/// Current UVR value from Banco de la República.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Uvr {
    pub value: Option<f64>,
    pub date: Option<String>,
    pub variation: Option<f64>,
    pub source: Option<String>,
}

/// Annual IPC inflation data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ipc {
    pub value: Option<f64>,
    #[serde(alias = "annual_variation")]
    pub annual_variation: Option<f64>,
    pub year: Option<i32>,
    pub date: Option<String>,
    pub source: Option<String>,
}

/// A mortgage product offered by a Colombian bank.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MortgageRate {
    pub banco: Option<String>,
    pub tipo_producto: Option<String>,
    pub tipo_tasa: Option<String>,
    pub tea: Option<f64>,
    pub descripcion: Option<String>,
    pub uvr: Option<bool>,
    pub spread_uvr_bps: Option<i32>,
    pub plazo_max_meses: Option<i32>,
    pub ltv_min: Option<f64>,
    pub ltv_max: Option<f64>,
    pub cuota_por_millon: Option<f64>,
    pub monto_minimo: Option<f64>,
    pub es_vis: Option<bool>,
    pub fecha_corte: Option<String>,
    pub cambio_anual_bps: Option<i32>,
}

/// A residential complex (conjunto residencial).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Complex {
    pub id: String,
    pub name: Option<String>,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    #[serde(default)]
    pub amenities: Vec<String>,
    pub total_units: Option<i32>,
    pub available_units: Option<i32>,
    #[serde(default)]
    pub images: Vec<String>,
}

/// A unit inside a residential complex.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildingUnit {
    pub id: String,
    pub unit_number: Option<String>,
    pub floor: Option<i32>,
    pub status: Option<String>,
    pub monthly_rent: Option<f64>,
    pub sale_price: Option<f64>,
}

/// A prepaid credit pack.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreditPack {
    pub calls: Option<i64>,
    #[serde(rename = "priceCOP")]
    pub price_cop: Option<i64>,
}

/// Prepaid credit balance and available packs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreditBalance {
    pub balance: Option<i64>,
    pub tier: Option<String>,
    #[serde(default)]
    pub packs: Vec<CreditPack>,
}

/// Response of the public health endpoint.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
