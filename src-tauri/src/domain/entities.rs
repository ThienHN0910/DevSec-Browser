use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserTab {
    pub id: String,
    pub title: String,
    pub url: String,
    pub is_isolated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SslCert {
    pub tls_version: String,
    pub cipher_suite: String,
    pub issuer: String,
    pub expiration_days: i64,
    pub critical_warning: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BannedDomain {
    pub domain: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CloudMetric {
    pub cpu_percent: f32,
    pub ram_percent: f32,
    pub disk_percent: f32,
    pub collected_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityHeaderAudit {
    pub csp: bool,
    pub hsts: bool,
    pub x_frame_options: bool,
    pub security_score: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortScanResult {
    pub port: u16,
    pub open: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayloadItem {
    pub category: String,
    pub payload: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogAnomalyReport {
    pub total_404: usize,
    pub total_500: usize,
    pub anomalous_spike: bool,
}
