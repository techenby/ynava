//! Run ynava as a native desktop app: Laravel for Rust serves on a private loopback port inside
//! this process, and Tauri shows it in the OS webview.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;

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

    let mut desktop = Desktop::new(app::configure);
    if let Some(base_path) = bundled_base_path() {
        desktop = desktop.env("APP_BASE_PATH", base_path.to_string_lossy());
    }

    desktop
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

/// In a packaged app, Laravel's base path is ynava's writable Application Support folder, with the
/// bundle's built frontend linked in as `public`: the bundle itself is read-only, and an app opened
/// from Finder starts in `/`. `None` when running from the project, where the defaults work...
fn bundled_base_path() -> Option<PathBuf> {
    let executable = std::env::current_exe().ok()?;
    let bundled_public = executable.parent()?.parent()?.join("Resources/public");
    if !bundled_public.join("build/manifest.json").is_file() {
        return None;
    }

    let base_path = PathBuf::from(std::env::var_os("HOME")?)
        .join("Library/Application Support/dev.ynava.desktop");
    std::fs::create_dir_all(&base_path).ok()?;

    let public = base_path.join("public");
    if std::fs::read_link(&public).ok().as_deref() != Some(bundled_public.as_path()) {
        let _ = std::fs::remove_file(&public);
        std::os::unix::fs::symlink(&bundled_public, &public).ok()?;
    }

    Some(base_path)
}
