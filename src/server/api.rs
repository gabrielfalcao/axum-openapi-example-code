use std::io;
use std::io::Error;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};

use axum::routing::MethodRouter;
use axum::{routing, Router};
use tokio::net::TcpListener;
use utoipa::openapi::{Paths, Schema};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

pub const CERTIFICATE_TAG: &str = "certificate";
pub const HEALTH_TAG: &str = "health";

#[derive(OpenApi)]
#[openapi(
        nest(
            (path = "/api/v1/certificate", api = super::certificate::CertificateApi),
            (path = "/api/health", api = super::health::HealthApi)
        ),
    )]
pub struct ApiDoc;

// pub fn make_routes() -> (
//     Vec<(String, utoipa::openapi::RefOr<Schema>)>,
//     Paths,
//     MethodRouter<_>,
// )
// {
//     let mut routes = routes!(health);
//     routes.extend(routes!(
//         super::inner::secret_handlers::get_secret,
//         super::inner::secret_handlers::post_secret
//     ));
//     routes
// }

pub async fn server(bind_addr: SocketAddrV4) -> Result<(), Error>
{
    let doc = ApiDoc::openapi();
    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", doc))
        .nest("/api/health", super::health::router().into())
        .nest(
            "/api/v1/certificate",
            super::certificate::router().into(),
        );

    let address = SocketAddr::from(bind_addr);
    let listener = TcpListener::bind(&address).await?;
    axum::serve(listener, app.into_make_service()).await
}
