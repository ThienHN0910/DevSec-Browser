mod application;
mod domain;
mod infrastructure;

use application::commands;
use infrastructure::persistence::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::verify_session,
            commands::store_secret,
            commands::read_secret,
            commands::audit_ssl,
            commands::inspect_headers,
            commands::scan_ports,
            commands::blocked_domain_check,
            commands::cloud_metrics,
            commands::control_service,
            commands::analyze_nginx_logs,
            commands::payload_library,
            commands::payload_injection_script
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
