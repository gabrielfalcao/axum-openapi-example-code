#![allow(unused)]
pub mod errors;
pub use errors::{Error, Result};

pub mod models;
pub use models::{Certificate, CertificateRequest};

pub mod server;
pub use server::{
    create_certificate, get_certificate, get_secret, health, post_secret,
    router, ApiDoc, CertificateApi, CERTIFICATE_TAG,
};

pub mod cli;
pub use cli::Cli;
