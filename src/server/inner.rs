use std::io;
use std::net::Ipv4Addr;

use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use utoipa_swagger_ui::SwaggerUi;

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
