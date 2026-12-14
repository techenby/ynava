#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod server;

use std::thread;

use server::Server;
use tauri::webview::NewWindowResponse;
use tauri::{AppHandle, Manager, RunEvent, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_opener::OpenerExt;

fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            // Its click script asks the app over IPC, which the app's localhost pages aren't allowed to use.
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .setup(|app| {
            // In development, `npm run dev` runs the server and the window opens the dev URL...
            if tauri::is_dev() {
                open_window(app.handle(), None)?;
                return Ok(());
            }

            let handle = app.handle().clone();

            thread::spawn(move || {
                if let Err(error) = start_server(&handle) {
                    handle
                        .dialog()
                        .message(error.to_string())
                        .title("Ynava couldn't start")
                        .kind(MessageDialogKind::Error)
                        .blocking_show();
                    handle.exit(1);
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building the Ynava desktop app");

    app.run(|app, event| {
        if let RunEvent::Exit = event
            && let Some(server) = app.try_state::<Server>()
        {
            server.stop();
        }
    });
}

fn start_server(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    app.manage(Server::start(app)?);
    app.state::<Server>().wait_until_ready(app)?;
    open_window(app, Some(server::url()))?;

    Ok(())
}

fn open_window(app: &AppHandle, url: Option<Url>) -> tauri::Result<()> {
    let mut config = app.config().app.windows[0].clone();
    let on_navigation = app.clone();
    let on_new_window = app.clone();

    if let Some(url) = url {
        config.url = WebviewUrl::External(url);
    }

    WebviewWindowBuilder::from_config(app, &config)?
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
