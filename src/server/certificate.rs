use std::io;
use std::net::Ipv4Addr;

use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

const CUSTOMER_TAG: &str = "customer";
const ORDER_TAG: &str = "order";

use crate::models::{Certificate, CertificateRequest};
use axum::Json;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

/// expose the Certificate OpenAPI to parent module
pub fn router() -> OpenApiRouter {
    OpenApiRouter::new().routes(routes!(get_certificate, create_certificate))
}

/// Get static certificate
#[utoipa::path(get, path = "", responses((status = OK, body = Certificate)), tag = super::CERTIFICATE_TAG)]
pub async fn get_certificate() -> Json<Certificate> {
    Json(Certificate {
        id: 100,
        name: String::from("Bill Book"),
    })
}

/// Create a certificate.
#[utoipa::path(post, path = "", responses((status = OK, body = Certificate)), tag = super::CERTIFICATE_TAG)]
pub async fn create_certificate(Json(certificate): Json<CertificateRequest>) -> Json<Certificate> {
    Json(Certificate {
        id: 120,
        name: certificate.name,
    })
}
