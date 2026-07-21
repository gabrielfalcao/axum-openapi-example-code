use std::io;

use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};
use tokio::net::TcpListener;
use utoipa::{OpenApi, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

const CUSTOMER_TAG: &str = "customer";
const ORDER_TAG: &str = "order";

#[derive(OpenApi)]
#[openapi(paths(get_certificate, create_certificate))]
pub struct CertificateApi;

use crate::models::{Certificate, CertificateRequest};
/// expose the Certificate OpenAPI to parent module
pub fn router() -> OpenApiRouter
{
    OpenApiRouter::new().routes(routes!(get_certificate, create_certificate))
}

/// Get static certificate
#[utoipa::path(get, path = "", responses((status = OK, body = Certificate)), tag = super::CERTIFICATE_TAG)]
pub async fn get_certificate() -> Json<Map<String, Value>>
{
    let mut result = Map::<String, Value>::new();
    result.insert(
        "id".to_string(),
        Value::Number(Number::from_f64(100.0).unwrap()),
    );
    result.insert("name".to_string(), Value::String("Foo Bar".to_string()));
    Json(result)
}

/// Create a certificate.
#[utoipa::path(post, path = "", responses((status = OK, body = Certificate)), tag = super::CERTIFICATE_TAG)]
pub async fn create_certificate(
    Json(certificate): Json<Map<String, Value>>,
) -> Json<Map<String, Value>>
{
    Json(certificate)
}
