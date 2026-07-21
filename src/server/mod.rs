pub mod certificate;
pub use certificate::{
    create_certificate, get_certificate, router as certificate_router, CertificateApi,
};

pub mod health;
pub use health::{get_health, router as health_router, HealthApi};

pub mod api;
pub use api::{server, ApiDoc, CERTIFICATE_TAG, HEALTH_TAG};

pub mod inner;
pub use inner::{get_secret, post_secret};
