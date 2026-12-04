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
        .configure_tauri(|builder| builder.plugin(app::services::desktop::open_links_in_browser()))
        .run(tauri::generate_context!())
        .expect("failed to launch ynava");
}
