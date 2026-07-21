use std::io;

use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Number, Value};
use tokio::net::TcpListener;
use utoipa::{OpenApi, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(paths(
    get_health,
))]
pub struct HealthApi;

/// expose the Health OpenAPI to parent module
pub fn router() -> OpenApiRouter
{
    OpenApiRouter::new().routes(routes!(get_health))
}

/// Get static health
#[utoipa::path(get, path = "", responses((status = OK, body = Map<String, Value>)), tag = super::HEALTH_TAG)]
pub async fn get_health() -> Json<Map<String, Value>>
{
    let mut result = Map::<String, Value>::new();
    result.insert("ok".to_string(), Value::Bool(true));
    Json(result)
}
