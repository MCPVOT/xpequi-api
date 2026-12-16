//! Unit tests for the client using an in-process mock HTTP server.
//! No test performs a live network request.

use std::time::Duration;

use httpmock::prelude::*;

use crate::{BenchmarkQuery, Client, Error, MortgageRateQuery, PropertyQuery};

#[tokio::test]
async fn list_properties_success_parses_typed_models_and_sends_bearer_header() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/properties")
            .query_param("city", "ibague")
            .query_param("limit", "2")
            .header("authorization", "Bearer pequi_xxx");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{
                    "data": [{
                        "id": "prop_1",
                        "name": "Apartamento Centro",
                        "address": "Calle 10 #3-15",
                        "city": "ibague",
                        "department": "Tolima",
                        "propertyType": "APARTMENT",
                        "listingType": "RENT",
                        "bedrooms": 2,
                        "bathrooms": 1,
                        "area": 65.5,
                        "monthlyRent": 1200000,
                        "salePrice": null,
                        "estrato": 3,
                        "images": ["https://example.com/a.jpg"],
                        "createdAt": "2026-01-01T00:00:00.000Z",
                        "unexpectedFutureField": true
                    }],
                    "meta": {"total": 1, "page": 1, "limit": 2}
                }"#,
            );
    });

    let client = Client::with_base_url(server.base_url(), "pequi_xxx").unwrap();
    let query = PropertyQuery {
        city: Some("ibague".into()),
        limit: Some(2),
        ..Default::default()
    };

    let properties = client.list_properties(&query).await.unwrap();

    assert_eq!(properties.len(), 1);
    let property = &properties[0];
    assert_eq!(property.id, "prop_1");
    assert_eq!(property.property_type.as_deref(), Some("APARTMENT"));
    assert_eq!(property.listing_type.as_deref(), Some("RENT"));
    assert_eq!(property.monthly_rent, Some(1_200_000.0));
    assert_eq!(property.sale_price, None);
    assert_eq!(property.estrato, Some(3));
    assert_eq!(property.images.len(), 1);
    mock.assert();
    mock.assert_calls(1);
}

#[tokio::test]
async fn search_properties_alias_hits_the_same_documented_endpoint() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/api/v1/properties");
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"data":[{"id":"prop_2","city":"bogota"}],"meta":{"total":1}}"#);
    });

    let client = Client::with_base_url(server.base_url(), "pequi_xxx").unwrap();
    let properties = client
        .search_properties(&PropertyQuery::default())
        .await
        .unwrap();

    assert_eq!(properties.len(), 1);
    assert_eq!(properties[0].id, "prop_2");
    mock.assert();
}

#[tokio::test]
async fn non_2xx_is_mapped_to_api_error_with_status_message_and_body() {
    let server = MockServer::start();
    let error_body = r#"{
        "error": "API key inválida.",
        "code": "INVALID_API_KEY",
        "recoverable": false,
        "requestId": "req_test"
    }"#;
    let mock = server.mock(|when, then| {
        when.method(GET).path("/api/v1/uvr");
        then.status(401)
            .header("content-type", "application/json")
            .body(error_body);
    });

    let client = Client::with_base_url(server.base_url(), "pequi_xxx").unwrap();
    let err = client.get_uvr().await.unwrap_err();

    match &err {
        Error::Api {
            status,
            message,
            body,
        } => {
            assert_eq!(*status, 401);
            assert_eq!(message, "API key inválida.");
            assert_eq!(body, error_body);
        }
        other => panic!("expected Error::Api, got {other:?}"),
    }
    assert!(err.to_string().contains("401"));
    mock.assert();
}

#[tokio::test]
async fn non_2xx_json_message_field_takes_precedence_over_error() {
    let server = MockServer::start();
    server.mock(|when, then| {
        when.method(GET).path("/api/v1/ipc");
        then.status(429)
            .header("content-type", "application/json")
            .body(r#"{"message":"Rate limit exceeded","error":"slow down","code":"RATE_LIMIT_EXCEEDED"}"#);
    });

    let client = Client::with_base_url(server.base_url(), "pequi_xxx").unwrap();
    let err = client.get_ipc().await.unwrap_err();

    match err {
        Error::Api {
            status, message, ..
        } => {
            assert_eq!(status, 429);
            assert_eq!(message, "Rate limit exceeded");
        }
        other => panic!("expected Error::Api, got {other:?}"),
    }
}

#[test]
fn missing_or_empty_api_key_is_a_config_error() {
    for key in ["", "   ", "\t\n"] {
        let err = Client::new(key).unwrap_err();
        assert!(
            matches!(err, Error::Config(ref message) if message.contains("API key")),
            "unexpected error for key {key:?}: {err:?}"
        );
    }

    let err = Client::builder().build().unwrap_err();
    assert!(matches!(err, Error::Config(_)));
}

#[test]
fn invalid_base_url_and_conflicting_builder_options_are_config_errors() {
    let err = Client::with_base_url("not a url", "pequi_xxx").unwrap_err();
    assert!(matches!(err, Error::Config(_)));

    let err = Client::with_base_url("ftp://xpequi.xyz", "pequi_xxx").unwrap_err();
    assert!(matches!(err, Error::Config(ref message) if message.contains("http")));

    let custom = reqwest::Client::builder().build().unwrap();
    let err = Client::builder()
        .api_key("pequi_xxx")
        .timeout(Duration::from_secs(5))
        .http_client(custom)
        .build()
        .unwrap_err();
    assert!(matches!(err, Error::Config(_)));
}

#[tokio::test]
async fn health_parses_status_and_extra_fields() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/health")
            .header("authorization", "Bearer pequi_xxx");
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"status":"ok","service":"pequi-api","timestamp":"2026-01-01T00:00:00Z"}"#);
    });

    let client = Client::with_base_url(server.base_url(), "pequi_xxx").unwrap();
    let health = client.health().await.unwrap();

    assert_eq!(health.status.as_deref(), Some("ok"));
    assert_eq!(
        health.extra.get("service").and_then(|v| v.as_str()),
        Some("pequi-api")
    );
    mock.assert();
}

#[tokio::test]
async fn base_url_with_api_v1_suffix_is_normalized() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/api/v1/barrios");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"data":[{"id":"b1","name":"Centro","estrato":3,"coordinates":{"lat":4.43,"lng":-75.23},"location":"Ibagué","description":"Centro"},{"id":"b2","name":"Rango","estrato":[2,3]}]}"#,
            );
    });

    let client =
        Client::with_base_url(format!("{}/api/v1/", server.base_url()), "pequi_xxx").unwrap();
    assert_eq!(client.base_url(), server.base_url().trim_end_matches('/'));

    let barrios = client.list_barrios(Some("ibague")).await.unwrap();
    assert_eq!(barrios.len(), 2);
    assert!(matches!(
        barrios[0].estrato,
        Some(crate::Estrato::Single(3))
    ));
    assert!(matches!(
        barrios[1].estrato,
        Some(crate::Estrato::Multiple(ref values)) if values == &[2, 3]
    ));
    mock.assert();
}

#[tokio::test]
async fn geocode_returns_none_when_data_is_null_and_sends_address_query() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/geocode")
            .query_param("address", "Calle 10 #3-15, Ibagué");
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"data":null,"meta":{"found":false}}"#);
    });

    let client = Client::with_base_url(server.base_url(), "pequi_xxx").unwrap();
    let result = client.geocode("Calle 10 #3-15, Ibagué").await.unwrap();

    assert_eq!(result, None);
    mock.assert();
}

#[tokio::test]
async fn benchmark_mortgage_complex_and_credit_models_deserialize() {
    let server = MockServer::start();
    let mock_benchmarks = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/benchmarks")
            .query_param("barrio", "centro")
            .query_param("tipo", "apartamento");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"data":[{"barrio":"centro","tipo":"apartamento","precioPromedioM2":3500000,"precioMinM2":3000000,"precioMaxM2":4000000,"muestras":12,"estrato":3,"source":"db"}]}"#,
            );
    });
    let mock_rates = server.mock(|when, then| {
        when.method(GET)
            .path("/api/v1/mortgage-rates")
            .query_param("product", "vis");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"data":[{"banco":"Banco Uno","tipoProducto":"vis","tipoTasa":"fija","tea":9.5,"uvr":false,"plazoMaxMeses":240,"esVis":true}],"meta":{"total":1}}"#,
            );
    });
    let mock_complex = server.mock(|when, then| {
        when.method(GET).path("/api/v1/complexes/parque%20central");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"data":{"id":"c1","name":"Parque Central","slug":"parque-central","address":"Calle 1","city":"ibague","amenities":["pool"],"totalUnits":120,"availableUnits":8,"images":[]}}"#,
            );
    });
    let mock_units = server.mock(|when, then| {
        when.method(GET).path("/api/v1/complexes/parque-central/units");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"data":[{"id":"u1","unitNumber":"101","floor":1,"status":"available","monthlyRent":900000,"salePrice":null}]}"#,
            );
    });
    let mock_credits = server.mock(|when, then| {
        when.method(GET).path("/api/v1/credits");
        then.status(200)
            .header("content-type", "application/json")
            .body(
                r#"{"data":{"balance":150,"tier":"PREPAGO","packs":[{"calls":50,"priceCOP":2500},{"calls":200,"priceCOP":8000}]}}"#,
            );
    });

    let client = Client::with_base_url(server.base_url(), "pequi_xxx").unwrap();

    let benchmarks = client
        .list_benchmarks(&BenchmarkQuery {
            barrio: Some("centro".into()),
            tipo: Some("apartamento".into()),
            city: None,
        })
        .await
        .unwrap();
    assert_eq!(benchmarks.len(), 1);
    assert_eq!(benchmarks[0].precio_promedio_m2, Some(3_500_000.0));

    let rates = client
        .list_mortgage_rates(&MortgageRateQuery {
            product: Some("vis".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(rates.len(), 1);
    assert_eq!(rates[0].banco.as_deref(), Some("Banco Uno"));
    assert_eq!(rates[0].es_vis, Some(true));

    let complex = client.get_complex("parque central").await.unwrap();
    assert_eq!(complex.id, "c1");
    assert_eq!(complex.amenities, vec!["pool".to_string()]);

    let units = client.list_complex_units("parque-central").await.unwrap();
    assert_eq!(units.len(), 1);
    assert_eq!(units[0].unit_number.as_deref(), Some("101"));

    let credits = client.get_credits().await.unwrap();
    assert_eq!(credits.balance, Some(150));
    assert_eq!(credits.packs.len(), 2);
    assert_eq!(credits.packs[1].price_cop, Some(8000));

    mock_benchmarks.assert();
    mock_rates.assert();
    mock_complex.assert();
    mock_units.assert();
    mock_credits.assert();
}

#[tokio::test]
async fn builder_with_timeout_and_http_client_works() {
    let server = MockServer::start();
    let mock = server.mock(|when, then| {
        when.method(GET).path("/api/v1/uvr");
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"data":{"value":396.54,"date":"2026-01-01","source":"default-uvr"}}"#);
    });

    let client = Client::builder()
        .base_url(server.base_url())
        .api_key("pequi_xxx")
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    let uvr = client.get_uvr().await.unwrap();
    assert_eq!(uvr.value, Some(396.54));

    let custom = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    let client = Client::builder()
        .base_url(server.base_url())
        .api_key("pequi_xxx")
        .http_client(custom)
        .build()
        .unwrap();
    let ipc_mock = server.mock(|when, then| {
        when.method(GET).path("/api/v1/ipc");
        then.status(200)
            .header("content-type", "application/json")
            .body(r#"{"data":{"value":5.2,"annualVariation":5.2,"year":2026,"source":"banrep"}}"#);
    });
    let ipc = client.get_ipc().await.unwrap();
    assert_eq!(ipc.annual_variation, Some(5.2));

    mock.assert();
    ipc_mock.assert();
}
