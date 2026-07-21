use std::io;
use std::net::{Ipv4Addr, SocketAddrV4};

use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

pub const CERTIFICATE_TAG: &str = "certificate";

#[derive(OpenApi)]
#[openapi(
    tags(
        (name = CERTIFICATE_TAG, description = "Certificate API endpoints")
    )
)]
pub struct ApiDoc;

/// Get health of the API.
#[utoipa::path(
    method(get, head),
    path = "/api/health",
    responses(
        (status = OK, description = "Success", body = str, content_type = "text/plain")
    )
)]
pub async fn health() -> &'static str
{
    "ok"
}

pub async fn server(bind_addr: SocketAddrV4) -> Result<(), io::Error>
{
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health))
        .nest("/api/certificate", super::certificate::router())
        .routes(routes!(
            super::inner::secret_handlers::get_secret,
            super::inner::secret_handlers::post_secret
        ))
        .split_for_parts();

    let router = router
        .merge(SwaggerUi::new("/swagger-ui").url("/apidoc/openapi.json", api));

    let listener = TcpListener::bind(bind_addr).await?;
    axum::serve(listener, router).await
}
