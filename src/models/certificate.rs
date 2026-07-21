use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// This is the certificate
#[derive(ToSchema, Serialize, Deserialize)]
pub struct CertificateRequest
{
    domain_name: String,
    common_name: String,
    is_ca: bool,
    no_ca: bool,
    self_signed: bool,
    not_after_days: usize,
    expire_at: DateTime<Utc>,
    alt_name_ip: Option<Vec<String>>,
    alt_name_dns: Option<Vec<String>>,
    alt_name_uri: Option<Vec<String>>,
    alt_name_rfc822: Option<Vec<String>>,
    organization_name: Option<String>,
    country_name: Option<String>,
    locality_name: Option<String>,
    state_or_province_name: Option<String>,
    organizational_unit_name: Option<String>,
    server_auth: Option<bool>,
    client_auth: Option<bool>,
    issuer_certificate: Option<String>,
    issuer_keypair: Option<String>,
    key_identifier_method_pre_specified: Option<Vec<String>>,
    serial_number: Option<String>,
    use_authority_key_identifier_extension: Option<bool>,
    ca_constrained_to_intermediate: Option<bool>,
}

/// This is the certificate
#[derive(ToSchema, Serialize, Deserialize)]
pub struct Certificate
{
    request: CertificateRequest,
    certificate: String, // base64
    keypair: String,     // base64
}
