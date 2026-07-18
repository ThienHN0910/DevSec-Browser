use crate::domain::entities::{SecurityHeaderAudit, SslCert};
use chrono::Utc;
use native_tls::TlsConnector;
use reqwest::header::{CONTENT_SECURITY_POLICY, STRICT_TRANSPORT_SECURITY, X_FRAME_OPTIONS};
use std::{
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};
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
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36")
        .danger_accept_invalid_certs(true)
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| format!("failed to build client: {e}"))?;

    let response = client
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
