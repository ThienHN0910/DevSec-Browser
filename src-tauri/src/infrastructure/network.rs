use crate::domain::entities::{
    CloudMetric, LogAnomalyReport, PortScanResult, SecurityHeaderAudit, SslCert,
};
use chrono::Utc;
use native_tls::TlsConnector;
use reqwest::header::{CONTENT_SECURITY_POLICY, STRICT_TRANSPORT_SECURITY, X_FRAME_OPTIONS};
use std::{
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};
use tokio::{net::TcpStream as TokioTcpStream, time::timeout};
use url::Url;
use x509_parser::parse_x509_certificate;

pub fn audit_ssl(url: &str) -> Result<SslCert, String> {
    let parsed = Url::parse(url).map_err(|_| "invalid URL".to_string())?;
    let host = parsed
        .host_str()
        .ok_or_else(|| "missing host".to_string())?;

    let tcp = TcpStream::connect_timeout(
        &(host, 443)
            .to_socket_addrs()
            .map_err(|_| "unable to resolve host".to_string())?
            .next()
            .ok_or_else(|| "unable to resolve host".to_string())?,
        Duration::from_secs(5),
    )
    .map_err(|e| format!("tcp connection failed: {e}"))?;

    let connector = TlsConnector::new().map_err(|e| format!("tls init failed: {e}"))?;
    let tls = connector
        .connect(host, tcp)
        .map_err(|e| format!("tls handshake failed: {e}"))?;

    let mut issuer = "Unknown issuer".to_string();
    let mut expiration_days = -1i64;

    if let Some(cert) = tls
        .peer_certificate()
        .map_err(|e| format!("certificate parsing failed: {e}"))?
    {
        let der = cert
            .to_der()
            .map_err(|e| format!("certificate serialization failed: {e}"))?;

        if let Ok((_, cert)) = parse_x509_certificate(&der) {
            issuer = cert.issuer().to_string();
            let expires_ts = cert.validity().not_after.timestamp();
            expiration_days = (expires_ts - Utc::now().timestamp()) / 86_400;
        }
    }

    Ok(SslCert {
        tls_version: "Native TLS handshake completed".to_string(),
        cipher_suite: "Platform-native cipher (opaque)".to_string(),
        issuer,
        expiration_days,
        critical_warning: false,
    })
}

pub async fn inspect_security_headers(url: &str) -> Result<SecurityHeaderAudit, String> {
    let response = reqwest::Client::new()
        .get(url)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;

    let headers = response.headers();
    let csp = headers.contains_key(CONTENT_SECURITY_POLICY);
    let hsts = headers.contains_key(STRICT_TRANSPORT_SECURITY);
    let xfo = headers.contains_key(X_FRAME_OPTIONS);

    let missing = [csp, hsts, xfo].iter().filter(|present| !**present).count() as u8;
    let score = 100u8.saturating_sub(missing * 30);

    Ok(SecurityHeaderAudit {
        csp,
        hsts,
        x_frame_options: xfo,
        security_score: score,
    })
}

pub async fn scan_ports(host: &str, ports: &[u16]) -> Vec<PortScanResult> {
    let mut results = Vec::with_capacity(ports.len());

    for port in ports {
        let target = format!("{host}:{port}");
        let open = timeout(Duration::from_millis(700), TokioTcpStream::connect(&target))
            .await
            .map(|res| res.is_ok())
            .unwrap_or(false);

        results.push(PortScanResult { port: *port, open });
    }

    results
}

pub fn mock_cloud_metrics() -> CloudMetric {
    CloudMetric {
        cpu_percent: 37.4,
        ram_percent: 64.2,
        disk_percent: 48.8,
        collected_at: Utc::now().to_rfc3339(),
    }
}

pub fn parse_nginx_logs(raw_logs: &str) -> LogAnomalyReport {
    let total_404 = raw_logs.matches(" 404 ").count();
    let total_500 = raw_logs.matches(" 500 ").count();

    LogAnomalyReport {
        total_404,
        total_500,
        anomalous_spike: total_404 > 10 || total_500 > 5,
    }
}
