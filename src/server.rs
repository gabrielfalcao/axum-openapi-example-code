use std::io;
use std::net::Ipv4Addr;

use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

const CUSTOMER_TAG: &str = "customer";
const ORDER_TAG: &str = "order";

#[derive(OpenApi)]
#[openapi(
    tags(
        (name = CUSTOMER_TAG, description = "Customer API endpoints"),
        (name = ORDER_TAG, description = "Order API endpoints")
    )
)]
struct ApiDoc;

/// Get health of the API.
#[utoipa::path(
    method(get, head),
    path = "/api/health",
    responses(
        (status = OK, description = "Success", body = str, content_type = "text/plain")
    )
)]
async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn server(bind_addr: SocketAddrV4) -> Result<(), io::Error> {
    let (router, api) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(health))
        .nest("/api/certificate", certificate::router())
        .routes(routes!(
            inner::secret_handlers::get_secret,
            inner::secret_handlers::post_secret
        ))
        .split_for_parts();

    let router = router.merge(SwaggerUi::new("/swagger-ui").url("/apidoc/openapi.json", api));

    let listener = TcpListener::bind(bind_addr).await?;
    axum::serve(listener, router).await
}


pub mod certificate {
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
    pub async fn create_certificate(
        Json(certificate): Json<CertificateRequest>,
    ) -> Json<Certificate> {
        Json(Certificate {
            id: 120,
            name: certificate.name,
        })
    }
}

mod inner {
    pub mod secret_handlers {

        /// This is some secret inner handler
        #[utoipa::path(get, path = "/api/inner/secret", responses((status = OK, body = str)))]
        pub async fn get_secret() -> &'static str {
            "secret"
        }

        /// Post some secret inner handler
        #[utoipa::path(post, path = "/api/inner/secret", responses((status = OK)))]
        pub async fn post_secret() {
            println!("You posted a secret")
        }
    }
}
