use crate::infrastructure::{crypto, network, persistence::AppState, validation::is_safe_token};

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
pub async fn proxy_html(url: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36")
        .danger_accept_invalid_certs(true)
        .build()
        .map_err(|e| format!("build client failed: {e}"))?;

    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let response = client.get(&url).send().await.map_err(|e| format!("request failed: {e}"))?;

    // Use the FINAL URL after redirects as base href (e.g. google.com -> www.google.com)
    let final_url = response.url().to_string();

    let status = response.status().as_u16();
    let mut resp_headers = std::collections::HashMap::new();
    for (k, v) in response.headers().iter() {
        if let Ok(s) = v.to_str() { resp_headers.insert(k.as_str().to_string(), s.to_string()); }
    }

    let html_raw = response.text().await.map_err(|e| format!("read body failed: {e}"))?;

    // Strip meta-refresh so the iframe doesn't navigate away on its own
    let html = html_raw
        .replace("http-equiv=\"refresh\"", "data-removed=\"refresh\"")
        .replace("http-equiv='refresh'", "data-removed='refresh'");

    if let Ok(mut h) = state.http_history.lock() {
        let mut req_h = std::collections::HashMap::new();
        req_h.insert("User-Agent".into(), "Chrome/122".into());
        h.push(crate::domain::entities::HttpRecord {
            id: uuid::Uuid::new_v4().to_string(),
            timestamp, method: "GET".into(), url: url.clone(),
            request_headers: req_h, request_body: String::new(),
            status, response_headers: resp_headers, response_body: html.clone(),
        });
    }

    // Inject base href (final_url) + navigation interception script
    let injection = format!(r#"<base href="{final_url}"><script>
(function(){{
  // Override window.location navigation to go through parent proxy
  function sendNav(url){{
    if(url&&url.startsWith('http')){{
      window.parent.postMessage({{type:'navigate',url:url}},'*');
    }}
  }}
  try{{
    var loc=window.location;
    Object.defineProperty(window,'location',{{
      get:function(){{return loc;}},
      set:function(v){{sendNav(v.toString());return false;}}
    }});
    var origAssign=loc.assign.bind(loc);
    loc.assign=function(u){{sendNav(u)||origAssign(u);}};
    var origReplace=loc.replace.bind(loc);
    loc.replace=function(u){{sendNav(u)||origReplace(u);}};
  }}catch(e){{}}
  // Intercept link clicks
  document.addEventListener('click',function(e){{
    var el=e.target.closest('a');
    if(!el||!el.href)return;
    if(el.href.startsWith('http')&&!el.href.startsWith('javascript:')){{
      e.preventDefault();e.stopPropagation();
      window.parent.postMessage({{type:'navigate',url:el.href}},'*');
    }}
  }},true);
  // Intercept form submissions
  document.addEventListener('submit',function(e){{
    var f=e.target;
    if(f&&f.action&&f.action.startsWith('http')){{
      e.preventDefault();
      var data=new URLSearchParams(new FormData(f)).toString();
      var dest=f.method.toLowerCase()==='get'&&data?f.action+'?'+data:f.action;
      window.parent.postMessage({{type:'navigate',url:dest}},'*');
    }}
  }},true);
}})();
</script>"#);

    let low = html.to_lowercase();
    let pos = low.find("<head>").map(|p| p+6)
        .or_else(|| low.find("<head ").and_then(|p| html[p..].find('>').map(|q| p+q+1)))
        .or_else(|| low.find("<html>").map(|p| p+6))
        .or_else(|| low.find("<html ").and_then(|p| html[p..].find('>').map(|q| p+q+1)))
        .unwrap_or(0);

    let mut out = html;
    out.insert_str(pos, &injection);
    Ok(out)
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
