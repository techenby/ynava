use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_rust_tauri::TauriServiceProvider;

use crate::routes;

/// The application shared by web mode, desktop mode and tests.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(TauriServiceProvider);
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_views(|views, _| {
            views.namespace("ynava", laravel::embed!("resources/views"));
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes);
        })
}
