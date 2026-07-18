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
            commands::blocked_domain_check,
            commands::proxy_html,
            commands::get_http_history,
            commands::clear_http_history,
            commands::send_repeater_request
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
