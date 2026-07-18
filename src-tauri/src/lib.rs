mod application;
mod domain;
mod infrastructure;

use application::commands;
use infrastructure::persistence::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(AppState::default())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Create a child webview "browser" inside the main window.
            let window = app.get_webview_window("main").expect("main window not found");
            
            // Build the webview but don't auto_resize so we can control it manually
            let builder = tauri::webview::WebviewBuilder::new(
                "browser",
                tauri::WebviewUrl::External("about:blank".parse().unwrap()),
            );
            
            let webview_ref: &tauri::webview::Webview<_> = window.as_ref();
            let raw_window = webview_ref.window();
            let webview = raw_window.add_child(
                builder,
                tauri::LogicalPosition::new(0.0, 0.0),
                tauri::LogicalSize::new(1.0, 1.0),
            )?;
            webview.hide().unwrap();
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::verify_session,
            commands::store_secret,
            commands::read_secret,
            commands::audit_ssl,
            commands::inspect_headers,
            commands::blocked_domain_check,
            commands::get_http_history,
            commands::clear_http_history,
            commands::send_repeater_request,
            commands::browser_navigate,
            commands::browser_resize,
            commands::browser_show,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
