use app::services::desktop::is_app_url;
use tauri::Url;

#[test]
fn only_ynavas_own_pages_stay_in_the_window() {
    let url = |text: &str| Url::parse(text).unwrap();

    assert!(is_app_url(&url("http://127.0.0.1:54812/clients/1")));
    assert!(is_app_url(&url("http://localhost:8000/settings")));
    assert!(is_app_url(&url("about:blank")));

    assert!(!is_app_url(&url(
        "https://acme.atlassian.net/browse/ABC-123"
    )));
    assert!(!is_app_url(&url("https://trello.com/c/AbCd1234")));
    assert!(!is_app_url(&url(
        "https://github.com/acme/monorepo/pull/482"
    )));
    assert!(!is_app_url(&url("mailto:someone@example.com")));
}
