use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel_rust_tauri::TauriServiceProvider;

use crate::actions::sync_stale_clients;
use crate::http::middleware::share_client_rail;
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
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(share_client_rail);
            });
        })
        .with_ticks(|ticks, _| {
            ticks
                .every(1.minute(), sync_stale_clients)
                .name("sync-clients");
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes);
        })
}
