use axum::extract::Json;
use axum::routing::put;
use axum::Router;
use axum_api::{app, Result};
use axum_test::TestServer;
use serde_json::{json, Value};

#[tokio::test(flavor = "multi_thread", worker_threads = 1)]
async fn test_health_api() -> Result<()>
{
    let app = app();
    let server = TestServer::new(app);
    let response = server.get("/api/health").await;

    assert_eq!(response.status_code(), 200);
    assert_eq!(response.as_bytes().to_vec(), b"{\"ok\":true}");
    Ok(())
}
