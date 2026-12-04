//! Run Tasks as a native desktop app: Laravel for Rust serves on a private loopback port inside
//! this process, and Tauri shows it in the OS webview.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use laravel_rust_tauri::{Desktop, TraySpec};

fn main() {
    let tray = TraySpec::new().tooltip("Tasks").menu(|menu| {
        menu.show_main_window("show", "Show Tasks")
            .separator()
            .quit("quit", "Quit Tasks")
    });

    Desktop::new(tasks_desktop::configure)
        .title("Tasks")
        .size(480.0, 640.0)
        .min_size(380.0, 420.0)
        .sqlite("tasks.sqlite")
        .auto_migrate(true)
        .hide_on_close(true)
        .default_menu()
        .tray(tray)
        .run(tauri::generate_context!())
        .expect("failed to launch the Tasks desktop app");
}
