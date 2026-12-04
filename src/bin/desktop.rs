//! Run ynava as a native desktop app: Laravel for Rust serves on a private loopback port inside
//! this process, and Tauri shows it in the OS webview.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use laravel_rust_tauri::{Desktop, MenuItemSpec, TraySpec};

fn main() {
    let tray = TraySpec::new().tooltip("ynava").menu(|menu| {
        menu.show_main_window("show", "Show ynava")
            .entry(MenuItemSpec::new("settings", "Settings…").open_window(
                "settings",
                "ynava Settings",
                "/settings",
                560.0,
                440.0,
            ))
            .separator()
            .quit("quit", "Quit ynava")
    });

    Desktop::new(app::configure)
        .title("ynava")
        .size(1000.0, 760.0)
        .min_size(640.0, 480.0)
        .sqlite("ynava.sqlite")
        .auto_migrate(true)
        .hide_on_close(true)
        .default_menu()
        .tray(tray)
        // The desktop's embedded server doesn't run ticks, so it checks for clients due a sync itself...
        .on_ready(|app, _tauri| async move {
            loop {
                app.scope(async || {
                    if let Err(error) = app::actions::sync_stale_clients().await {
                        tracing::warn!(%error, "Couldn't sync clients");
                    }
                    laravel::task::sleep(std::time::Duration::from_secs(60)).await;
                })
                .await;
            }
        })
        .configure_tauri(|builder| builder.plugin(app::services::desktop::open_links_in_browser()))
        .run(tauri::generate_context!())
        .expect("failed to launch ynava");
}
