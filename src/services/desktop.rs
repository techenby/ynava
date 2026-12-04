use laravel_rust_tauri::Tauri;

/// Ask in a native dialog when running as the desktop app; the web version doesn't ask.
pub async fn confirm(tauri: &Tauri, title: &str, message: &str) -> laravel::Result<bool> {
    if !tauri.is_desktop() {
        return Ok(true);
    }

    Ok(tauri.dialog().confirm(title, message).await?)
}
