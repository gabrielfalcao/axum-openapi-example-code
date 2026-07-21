pub mod certificate;
pub use certificate::{
    create_certificate, get_certificate, router as certificate_router,
    CertificateApi,
};

pub mod health;
pub use health::{get_health, router as health_router, HealthApi};

pub mod api;
pub use api::{server, app, ApiDoc, CERTIFICATE_TAG, HEALTH_TAG, SECRET_TAG};

pub(crate) mod secret;
pub use secret::{create_secret, get_secret, router, SecretApi};
