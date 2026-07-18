use crate::infrastructure::{crypto, network, persistence::AppState, validation::is_safe_token};
use tauri::Manager;

#[tauri::command]
pub fn verify_session(session_token: String) -> bool { session_token.len() >= 16 }

#[tauri::command]
pub fn store_secret(key: String, value: String, master_password: String, state: tauri::State<AppState>) -> Result<(), String> {
    if !is_safe_token(&key) { return Err("invalid key format".to_string()); }
    let encrypted = crypto::encrypt(&master_password, &value)?;
    state.encrypted_vault.lock().map_err(|_| "lock poisoned".to_string())?.insert(key, encrypted);
    Ok(())
}

#[tauri::command]
pub fn read_secret(key: String, master_password: String, state: tauri::State<AppState>) -> Result<String, String> {
    if !is_safe_token(&key) { return Err("invalid key format".to_string()); }
    let vault = state.encrypted_vault.lock().map_err(|_| "lock poisoned".to_string())?;
    let enc = vault.get(&key).ok_or_else(|| "secret not found".to_string())?;
    crypto::decrypt(&master_password, enc)
}

#[tauri::command]
pub fn audit_ssl(url: String) -> Result<crate::domain::entities::SslCert, String> {
    network::audit_ssl(&url)
}

#[tauri::command]
pub async fn inspect_headers(url: String) -> Result<crate::domain::entities::SecurityHeaderAudit, String> {
    network::inspect_security_headers(&url).await
}

#[tauri::command]
pub fn blocked_domain_check(domain: String, state: tauri::State<AppState>) -> Result<bool, String> {
    Ok(state.blocked_domains.lock().map_err(|_| "lock poisoned".to_string())?.iter().any(|v| domain.contains(v)))
}

#[tauri::command]
pub fn get_http_history(state: tauri::State<AppState>) -> Result<Vec<crate::domain::entities::HttpRecord>, String> {
    Ok(state.http_history.lock().map_err(|_| "lock poisoned".to_string())?.clone())
}

#[tauri::command]
pub fn clear_http_history(state: tauri::State<AppState>) -> Result<(), String> {
    state.http_history.lock().map_err(|_| "lock poisoned".to_string())?.clear();
    Ok(())
}

#[tauri::command]
pub fn browser_navigate(url: String, app_handle: tauri::AppHandle) -> Result<(), String> {
    if let Some(webview) = app_handle.get_webview("browser") {
        let js = format!("window.location.href = '{}';", url.replace("'", "\\'"));
        webview.eval(&js).map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err("Browser webview not found".to_string())
    }
}

#[tauri::command]
pub fn browser_resize(x: f64, y: f64, width: f64, height: f64, app_handle: tauri::AppHandle) -> Result<(), String> {
    if let Some(webview) = app_handle.get_webview("browser") {
        webview.set_position(tauri::Position::Logical(tauri::LogicalPosition::new(x, y))).map_err(|e| e.to_string())?;
        webview.set_size(tauri::Size::Logical(tauri::LogicalSize::new(width, height))).map_err(|e| e.to_string())?;
        Ok(())
    } else {
        Err("Browser webview not found".to_string())
    }
}

#[tauri::command]
pub fn browser_show(show: bool, app_handle: tauri::AppHandle) -> Result<(), String> {
    if let Some(webview) = app_handle.get_webview("browser") {
        if show {
            webview.show().map_err(|e| e.to_string())?;
        } else {
            webview.hide().map_err(|e| e.to_string())?;
        }
        Ok(())
    } else {
        Err("Browser webview not found".to_string())
    }
}

#[tauri::command]
pub async fn send_repeater_request(
    method: String, url: String,
    headers: std::collections::HashMap<String, String>, body: String,
) -> Result<crate::domain::entities::RepeaterResponse, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36")
        .danger_accept_invalid_certs(true)
        .build().map_err(|e| format!("build client failed: {e}"))?;

    let m = reqwest::Method::from_bytes(method.as_bytes()).map_err(|_| "invalid method".to_string())?;
    let mut req = client.request(m, &url);
    for (k,v) in headers { req = req.header(k, v); }
    if !body.is_empty() { req = req.body(body); }

    let resp = req.send().await.map_err(|e| format!("request failed: {e}"))?;
    let status = resp.status().as_u16();
    let mut resp_headers = std::collections::HashMap::new();
    for (k,v) in resp.headers().iter() {
        if let Ok(s) = v.to_str() { resp_headers.insert(k.as_str().to_string(), s.to_string()); }
    }
    let body_text = resp.text().await.unwrap_or_else(|_| "[unreadable]".into());
    Ok(crate::domain::entities::RepeaterResponse { status, headers: resp_headers, body: body_text })
}
