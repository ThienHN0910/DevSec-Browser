use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SslCert {
    pub tls_version: String,
    pub cipher_suite: String,
    pub issuer: String,
    pub expiration_days: i64,
    pub critical_warning: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityHeaderAudit {
    pub csp: bool,
    pub hsts: bool,
    pub x_frame_options: bool,
    pub security_score: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpRecord {
    pub id: String,
    pub timestamp: String,
    pub method: String,
    pub url: String,
    pub request_headers: std::collections::HashMap<String, String>,
    pub request_body: String,
    pub status: u16,
    pub response_headers: std::collections::HashMap<String, String>,
    pub response_body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepeaterResponse {
    pub status: u16,
    pub headers: std::collections::HashMap<String, String>,
    pub body: String,
}
