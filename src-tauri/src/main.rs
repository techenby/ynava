#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Url, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

fn main() {
    tauri::Builder::default()
        .plugin(
            // Its click script asks the app over IPC, which the app's localhost pages aren't allowed to use.
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .setup(|app| {
            let config = &app.config().app.windows[0];
            let on_navigation = app.handle().clone();
            let on_new_window = app.handle().clone();

            WebviewWindowBuilder::from_config(app.handle(), config)?
                .on_navigation(move |url| {
                    if is_app_url(url) {
                        return true;
                    }

                    open_in_browser(&on_navigation, url);
                    false
                })
                .on_new_window(move |url, _| {
                    open_in_browser(&on_new_window, &url);
                    NewWindowResponse::Deny
                })
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running the Ynava desktop app");
}

fn is_app_url(url: &Url) -> bool {
    matches!(url.host_str(), Some("localhost" | "127.0.0.1")) || url.scheme() == "tauri"
}

/// Links that leave the app open in the default browser rather than replacing the app inside its window.
fn open_in_browser(app: &AppHandle, url: &Url) {
    if let Err(error) = app.opener().open_url(url.as_str(), None::<&str>) {
        eprintln!("could not open {url}: {error}");
    }
}
