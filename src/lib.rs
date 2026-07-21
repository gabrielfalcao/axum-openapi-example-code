#![allow(unused)]
pub mod errors;
pub use errors::{Error, Result};

pub mod models;
pub use models::{Certificate, CertificateRequest};

pub mod server;
pub use server::{
   app, create_certificate, create_secret, get_certificate, get_health, get_secret,
    router, server, ApiDoc, CertificateApi, HealthApi, SecretApi,
    CERTIFICATE_TAG, HEALTH_TAG, SECRET_TAG,
};

pub mod cli;
pub use cli::Cli;
