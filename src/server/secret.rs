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
    get_secret,
    create_secret
))]
pub struct SecretApi;

/// expose the Secret OpenAPI to parent module
pub fn router() -> OpenApiRouter
{
    OpenApiRouter::new().routes(routes!(get_secret, create_secret))
}

/// Retrieve secret
#[utoipa::path(get, path = "", responses((status = OK, body = Map<String, Value>)), tag = super::SECRET_TAG)]
pub async fn get_secret() -> Json<Map<String, Value>>
{
    let mut result = Map::<String, Value>::new();
    result.insert(
        "id".to_string(),
        Value::Number(Number::from_f64(100.0).unwrap()),
    );
    result.insert("name".to_string(), Value::String("Foo Bar".to_string()));
    Json(result)
}

/// Authenticate.
#[utoipa::path(post, path = "", responses((status = OK, body = Map<String, Value>)), tag = super::SECRET_TAG)]
pub async fn create_secret(
    Json(secret): Json<Map<String, Value>>,
) -> Json<Map<String, Value>>
{
    Json(secret)
}
