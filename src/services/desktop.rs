use laravel_rust_tauri::Tauri;
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Runtime, Url};
use tauri_plugin_opener::OpenerExt;

/// Ask in a native dialog when running as the desktop app; the web version doesn't ask.
pub async fn confirm(tauri: &Tauri, title: &str, message: &str) -> laravel::Result<bool> {
    if !tauri.is_desktop() {
        return Ok(true);
    }

    Ok(tauri.dialog().confirm(title, message).await?)
}

/// Open links to other sites, like Jira, Trello and GitHub, in the default browser instead of
/// navigating ynava's window away from the app.
pub fn open_links_in_browser<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("open-links-in-browser")
        .on_navigation(|webview, url| {
            if is_app_url(url) {
                return true;
            }

            if let Err(error) = webview.opener().open_url(url.as_str(), None::<&str>) {
                tracing::warn!(%url, %error, "Couldn't open the link in the browser");
            }
            false
        })
        .build()
}

/// Whether a URL belongs to ynava itself: its loopback server, or a page the webview makes up...
#[must_use]
pub fn is_app_url(url: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => matches!(url.host_str(), Some("127.0.0.1" | "localhost")),
        "mailto" | "tel" => false,
        _ => true,
    }
}
