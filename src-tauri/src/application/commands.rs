use crate::{
    domain::entities::{PayloadItem, PortScanResult},
    infrastructure::{crypto, network, persistence::AppState, validation::is_safe_token},
};

#[tauri::command]
pub fn verify_session(session_token: String) -> bool {
    session_token.len() >= 16
}

#[tauri::command]
pub fn store_secret(
    key: String,
    value: String,
    master_password: String,
    state: tauri::State<AppState>,
) -> Result<(), String> {
    if !is_safe_token(&key) {
        return Err("invalid key format".to_string());
    }

    let encrypted = crypto::encrypt(&master_password, &value)?;
    let mut vault = state
        .encrypted_vault
        .lock()
        .map_err(|_| "vault lock poisoned".to_string())?;
    vault.insert(key, encrypted);
    Ok(())
}

#[tauri::command]
pub fn read_secret(
    key: String,
    master_password: String,
    state: tauri::State<AppState>,
) -> Result<String, String> {
    if !is_safe_token(&key) {
        return Err("invalid key format".to_string());
    }

    let vault = state
        .encrypted_vault
        .lock()
        .map_err(|_| "vault lock poisoned".to_string())?;

    let encrypted = vault
        .get(&key)
        .ok_or_else(|| "secret not found".to_string())?;

    crypto::decrypt(&master_password, encrypted)
}

#[tauri::command]
pub fn audit_ssl(url: String) -> Result<crate::domain::entities::SslCert, String> {
    network::audit_ssl(&url)
}

#[tauri::command]
pub async fn inspect_headers(
    url: String,
) -> Result<crate::domain::entities::SecurityHeaderAudit, String> {
    network::inspect_security_headers(&url).await
}

#[tauri::command]
pub async fn scan_ports(host: String) -> Result<Vec<PortScanResult>, String> {
    Ok(network::scan_ports(&host, &[22, 80, 443, 8080]).await)
}

#[tauri::command]
pub fn blocked_domain_check(domain: String, state: tauri::State<AppState>) -> Result<bool, String> {
    let blocked_domains = state
        .blocked_domains
        .lock()
        .map_err(|_| "blocked domains lock poisoned".to_string())?;

    Ok(blocked_domains.iter().any(|value| domain.contains(value)))
}

#[tauri::command]
pub fn cloud_metrics() -> crate::domain::entities::CloudMetric {
    network::mock_cloud_metrics()
}

#[tauri::command]
pub fn control_service(service: String, action: String) -> Result<String, String> {
    if !is_safe_token(&service) || !is_safe_token(&action) {
        return Err("unsafe service input blocked".to_string());
    }

    let allowed_actions = ["restart", "reload", "status"];
    if !allowed_actions.contains(&action.as_str()) {
        return Err("action not allowed".to_string());
    }

    Ok(format!(
        "Command accepted in safe mock mode: {} {}",
        service, action
    ))
}

#[tauri::command]
pub fn analyze_nginx_logs(log_blob: String) -> crate::domain::entities::LogAnomalyReport {
    network::parse_nginx_logs(&log_blob)
}

#[tauri::command]
pub fn payload_library() -> Vec<PayloadItem> {
    vec![
        PayloadItem {
            category: "SQLi".to_string(),
            payload: "' OR 1=1 --".to_string(),
        },
        PayloadItem {
            category: "XSS".to_string(),
            payload: "<script>alert('xss')</script>".to_string(),
        },
        PayloadItem {
            category: "Path Traversal".to_string(),
            payload: "../../../../etc/passwd".to_string(),
        },
    ]
}

#[tauri::command]
pub fn payload_injection_script(payload: String) -> String {
    let encoded_payload = payload
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "");

    format!(
        "(() => {{ const el = document.activeElement; if (el && 'value' in el) {{ el.value = \"{}\"; el.dispatchEvent(new Event('input', {{ bubbles: true }})); }} }})()",
        encoded_payload
    )
}
