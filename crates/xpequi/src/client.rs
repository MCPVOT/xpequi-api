//! HTTP client for the Pequi API.

use std::time::Duration;

use reqwest::header::{HeaderValue, ACCEPT, AUTHORIZATION};
use reqwest::{Method, Url};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;

use crate::error::Error;
use crate::models::{
    Barrio, Benchmark, BenchmarkQuery, BuildingUnit, Complex, CreditBalance, GeocodeResult,
    HealthResponse, Ipc, MortgageRate, MortgageRateQuery, Property, PropertyQuery, Uvr,
};

/// Default Pequi API origin. `/api/v1` is appended to endpoint paths.
pub const DEFAULT_BASE_URL: &str = "https://xpequi.xyz";

const API_PREFIX: &str = "/api/v1";
const HEALTH_PATH: &str = "/api/health";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Async client for the Pequi API.
#[derive(Debug, Clone)]
pub struct Client {
    base_url: String,
    authorization: HeaderValue,
    http: reqwest::Client,
}

impl Client {
    /// Creates a client for `https://xpequi.xyz` with the given API key.
    ///
    /// Returns [`Error::Config`] when the API key is empty.
    pub fn new(api_key: impl Into<String>) -> Result<Self, Error> {
        Self::builder().api_key(api_key).build()
    }

    /// Creates a client with a custom base URL (for example a mock server or
    /// a proxy). A trailing `/api/v1` is accepted and normalized away.
    pub fn with_base_url(
        base_url: impl Into<String>,
        api_key: impl Into<String>,
    ) -> Result<Self, Error> {
        Self::builder().base_url(base_url).api_key(api_key).build()
    }

    /// Starts a builder for advanced configuration (timeouts, custom
    /// `reqwest::Client`, base URL, API key).
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// Returns the normalized base URL used by this client.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    // ── Documented GET endpoints ────────────────────────────────────

    /// `GET /api/health` — public API status endpoint.
    pub async fn health(&self) -> Result<HealthResponse, Error> {
        let url = self.root_url(HEALTH_PATH)?;
        let value = self.send_get::<()>(url, None).await?;
        Ok(serde_json::from_value(value)?)
    }

    /// `GET /api/v1/properties` — search properties with filters.
    pub async fn list_properties(&self, query: &PropertyQuery) -> Result<Vec<Property>, Error> {
        let url = self.api_url("/properties")?;
        let value = self.send_get(url, Some(query)).await?;
        extract_data(value)
    }

    /// Alias for [`Client::list_properties`]; the docs call this operation
    /// "search properties" (`listProperties`).
    pub async fn search_properties(&self, query: &PropertyQuery) -> Result<Vec<Property>, Error> {
        self.list_properties(query).await
    }

    /// `GET /api/v1/barrios` — neighborhoods with stratum and coordinates.
    /// Pass `None` to use the API default city (`ibague`).
    pub async fn list_barrios(&self, city: Option<&str>) -> Result<Vec<Barrio>, Error> {
        #[derive(Serialize)]
        struct Query<'a> {
            #[serde(skip_serializing_if = "Option::is_none")]
            city: Option<&'a str>,
        }

        let url = self.api_url("/barrios")?;
        let value = self.send_get(url, Some(&Query { city })).await?;
        extract_data(value)
    }

    /// `GET /api/v1/benchmarks` — reference prices per square meter.
    pub async fn list_benchmarks(&self, query: &BenchmarkQuery) -> Result<Vec<Benchmark>, Error> {
        let url = self.api_url("/benchmarks")?;
        let value = self.send_get(url, Some(query)).await?;
        extract_data(value)
    }

    /// `GET /api/v1/geocode` — address to coordinates. Returns `None` when
    /// the API answers with `data: null` (address not found).
    pub async fn geocode(&self, address: &str) -> Result<Option<GeocodeResult>, Error> {
        #[derive(Serialize)]
        struct Query<'a> {
            address: &'a str,
        }

        let url = self.api_url("/geocode")?;
        let value = self.send_get(url, Some(&Query { address })).await?;
        extract_data(value)
    }

    /// `GET /api/v1/uvr` — current UVR value.
    pub async fn get_uvr(&self) -> Result<Uvr, Error> {
        let url = self.api_url("/uvr")?;
        let value = self.send_get::<()>(url, None).await?;
        extract_data(value)
    }

    /// `GET /api/v1/ipc` — annual IPC inflation.
    pub async fn get_ipc(&self) -> Result<Ipc, Error> {
        let url = self.api_url("/ipc")?;
        let value = self.send_get::<()>(url, None).await?;
        extract_data(value)
    }

    /// `GET /api/v1/mortgage-rates` — Colombian mortgage products.
    pub async fn list_mortgage_rates(
        &self,
        query: &MortgageRateQuery,
    ) -> Result<Vec<MortgageRate>, Error> {
        let url = self.api_url("/mortgage-rates")?;
        let value = self.send_get(url, Some(query)).await?;
        extract_data(value)
    }

    /// `GET /api/v1/complexes` — residential complexes.
    pub async fn list_complexes(&self) -> Result<Vec<Complex>, Error> {
        let url = self.api_url("/complexes")?;
        let value = self.send_get::<()>(url, None).await?;
        extract_data(value)
    }

    /// `GET /api/v1/complexes/{slug}` — details of one complex.
    pub async fn get_complex(&self, slug: &str) -> Result<Complex, Error> {
        let path = format!("/complexes/{}", encode_path_segment(slug));
        let url = self.api_url(&path)?;
        let value = self.send_get::<()>(url, None).await?;
        extract_data(value)
    }

    /// `GET /api/v1/complexes/{slug}/units` — units inside a complex.
    pub async fn list_complex_units(&self, slug: &str) -> Result<Vec<BuildingUnit>, Error> {
        let path = format!("/complexes/{}/units", encode_path_segment(slug));
        let url = self.api_url(&path)?;
        let value = self.send_get::<()>(url, None).await?;
        extract_data(value)
    }

    /// `GET /api/v1/credits` — prepaid credit balance and packs.
    pub async fn get_credits(&self) -> Result<CreditBalance, Error> {
        let url = self.api_url("/credits")?;
        let value = self.send_get::<()>(url, None).await?;
        extract_data(value)
    }

    // ── Internal helpers ────────────────────────────────────────────

    fn root_url(&self, path: &str) -> Result<Url, Error> {
        Url::parse(&format!("{}{}", self.base_url, path))
            .map_err(|e| Error::Config(format!("invalid request URL: {e}")))
    }

    fn api_url(&self, path: &str) -> Result<Url, Error> {
        self.root_url(&format!("{API_PREFIX}{path}"))
    }

    async fn send_get<Q: Serialize + ?Sized>(
        &self,
        url: Url,
        query: Option<&Q>,
    ) -> Result<Value, Error> {
        let mut request = self
            .http
            .request(Method::GET, url)
            .header(ACCEPT, "application/json")
            .header(AUTHORIZATION, self.authorization.clone());

        if let Some(query) = query {
            request = request.query(query);
        }

        let response = request.send().await?;
        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            let message = error_message(&text, status);
            return Err(Error::Api {
                status: status.as_u16(),
                message,
                body: text,
            });
        }

        Ok(serde_json::from_str(&text)?)
    }
}

/// Builder for [`Client`].
#[derive(Debug, Clone)]
pub struct ClientBuilder {
    base_url: String,
    api_key: Option<String>,
    timeout: Option<Duration>,
    http_client: Option<reqwest::Client>,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            base_url: DEFAULT_BASE_URL.to_string(),
            api_key: None,
            timeout: None,
            http_client: None,
        }
    }
}

impl ClientBuilder {
    /// Sets the API origin. Defaults to `https://xpequi.xyz`.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Sets the API key used for `Authorization: Bearer <key>`.
    pub fn api_key(mut self, api_key: impl Into<String>) -> Self {
        self.api_key = Some(api_key.into());
        self
    }

    /// Sets the request timeout. Defaults to 30 seconds when no custom
    /// `http_client` is supplied. Cannot be combined with `http_client`.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Supplies a preconfigured `reqwest::Client`. Cannot be combined with
    /// `timeout`.
    pub fn http_client(mut self, http_client: reqwest::Client) -> Self {
        self.http_client = Some(http_client);
        self
    }

    /// Builds the client, validating configuration.
    pub fn build(self) -> Result<Client, Error> {
        let api_key = match self.api_key {
            Some(key) if !key.trim().is_empty() => key,
            _ => {
                return Err(Error::Config(
                    "API key is required and must not be empty (get one at https://xpequi.xyz/developers)"
                        .to_string(),
                ))
            }
        };

        let authorization = HeaderValue::from_str(&format!("Bearer {api_key}"))
            .map_err(|_| Error::Config("API key contains invalid header characters".to_string()))?;

        let base_url = normalize_base_url(&self.base_url)?;

        if self.timeout.is_some() && self.http_client.is_some() {
            return Err(Error::Config(
                "timeout cannot be combined with a custom http_client; set the timeout on \
                 reqwest::Client::builder() instead"
                    .to_string(),
            ));
        }

        let http = match self.http_client {
            Some(client) => client,
            None => {
                let timeout = self.timeout.unwrap_or(DEFAULT_TIMEOUT);
                reqwest::Client::builder().timeout(timeout).build()?
            }
        };

        Ok(Client {
            base_url,
            authorization,
            http,
        })
    }
}

fn normalize_base_url(input: &str) -> Result<String, Error> {
    let trimmed = input.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(Error::Config("base URL must not be empty".to_string()));
    }

    let without_api = trimmed.strip_suffix(API_PREFIX).unwrap_or(trimmed);
    let normalized = without_api.trim_end_matches('/').to_string();

    let parsed = Url::parse(&normalized)
        .map_err(|e| Error::Config(format!("invalid base URL `{input}`: {e}")))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(Error::Config(format!(
            "base URL must use http or https, got `{}`",
            parsed.scheme()
        )));
    }
    if parsed.host_str().is_none() {
        return Err(Error::Config(format!(
            "base URL `{input}` is missing a host"
        )));
    }
    if normalized.is_empty() {
        return Err(Error::Config("base URL must include an origin".to_string()));
    }

    Ok(normalized)
}

fn extract_data<T: DeserializeOwned>(value: Value) -> Result<T, Error> {
    let payload = match value {
        Value::Object(mut map) => {
            if let Some(data) = map.remove("data") {
                data
            } else if let Some(properties) = map.remove("properties") {
                properties
            } else {
                Value::Object(map)
            }
        }
        other => other,
    };
    Ok(serde_json::from_value(payload)?)
}

fn error_message(body: &str, status: reqwest::StatusCode) -> String {
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(body) {
        for key in ["message", "error"] {
            if let Some(message) = map.get(key).and_then(Value::as_str) {
                if !message.is_empty() {
                    return message.to_string();
                }
            }
        }
    }
    status
        .canonical_reason()
        .map(str::to_string)
        .unwrap_or_else(|| format!("HTTP {}", status.as_u16()))
}

fn encode_path_segment(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
