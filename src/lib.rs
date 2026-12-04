//! Tasks: a tiny Laravel for Rust app that runs as a web server (`cargo run`) or as a native
//! desktop app (`cargo run --bin desktop`) from the same routes and handlers.

use laravel::Application;
use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Redirect, Request};
use laravel::routing::Params;
use laravel::session::Session;
use laravel::view::{View, data, view};
use laravel_rust_tauri::{Tauri, TauriServiceProvider};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
struct Task {
    id: i64,
    title: String,
    done: bool,
}

#[laravel::input]
struct TaskForm {
    title: String,
}

/// The application shared by web mode, desktop mode and tests.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(TauriServiceProvider);
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_views(|views, _| {
            views.namespace("tasks", laravel::embed!("resources/views"));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", index);
                route.post("/tasks", store);
                route.post("/tasks/{id}/toggle", toggle);
                route.post("/tasks/{id}/delete", destroy);
            });
        })
}

async fn load_tasks() -> laravel::Result<Vec<Task>> {
    let rows = laravel::db::query!("SELECT id, title, done FROM tasks ORDER BY done ASC, id DESC")
        .select()
        .await?;

    rows.into_iter()
        .map(|row| {
            Ok(Task {
                id: row.try_get("id")?,
                title: row.try_get("title")?,
                done: row.try_get("done")?,
            })
        })
        .collect()
}

async fn open_task_count() -> laravel::Result<i64> {
    Ok(laravel::db::query!("SELECT COUNT(*) FROM tasks WHERE done = 0")
        .scalar::<i64>()
        .await?
        .unwrap_or(0))
}

/// Keep the menu bar icon's tooltip in step with the number of open tasks.
async fn refresh_tray(tauri: &Tauri) -> laravel::Result<()> {
    if tauri.is_desktop() {
        let open = open_task_count().await?;
        let _ = tauri.set_tray_tooltip(format!("Tasks ({open} open)"));
    }
    Ok(())
}

async fn index(tauri: Inject<Tauri>, session: Session) -> laravel::Result<View> {
    refresh_tray(&tauri).await?;

    let tasks = load_tasks().await?;
    let open_count = tasks.iter().filter(|task| !task.done).count();
    let flash: Option<String> = session.get("flash");
    let csrf_token = laravel::session::csrf_token()?;
    let is_desktop = tauri.is_desktop();

    Ok(view(
        "tasks::index",
        data! { tasks, open_count, flash, csrf_token, is_desktop },
    ))
}

async fn store(tauri: Inject<Tauri>, request: Request) -> laravel::Result<Redirect> {
    let form: TaskForm = request.parse()?;
    let title = form.title.trim().to_owned();

    if !title.is_empty() {
        laravel::db::query!("INSERT INTO tasks (title, done) VALUES ({title}, 0)")
            .insert()
            .await?;
        refresh_tray(&tauri).await?;
    }

    Ok(Redirect::to("/"))
}

async fn toggle(Params(id): Params<i64>, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    laravel::db::query!("UPDATE tasks SET done = NOT done WHERE id = {id}")
        .update()
        .await?;

    let task = laravel::db::query!("SELECT title, done FROM tasks WHERE id = {id}")
        .select_one()
        .await?;

    if let Some(task) = task
        && tauri.is_desktop()
    {
        let done: bool = task.try_get("done")?;
        let title: String = task.try_get("title")?;
        if done {
            tauri.notify("Task completed", title)?;
        }
        refresh_tray(&tauri).await?;
    }

    Ok(Redirect::to("/"))
}

async fn destroy(Params(id): Params<i64>, tauri: Inject<Tauri>, session: Session) -> laravel::Result<Redirect> {
    if tauri.is_desktop() {
        let confirmed = tauri
            .dialog()
            .confirm("Delete task", "Delete this task permanently?")
            .await?;
        if !confirmed {
            session.flash("flash", "Kept the task.");
            return Ok(Redirect::to("/"));
        }
    }

    laravel::db::query!("DELETE FROM tasks WHERE id = {id}")
        .delete()
        .await?;
    refresh_tray(&tauri).await?;

    session.flash("flash", "Task deleted.");
    Ok(Redirect::to("/"))
}

#[cfg(test)]
mod tests {
    use laravel::testing::{MakesConsoleRequests as _, MakesHttpRequests as _};
    use laravel_rust_tauri::storage::sqlite_url_for_path;
    use laravel_rust_tauri::testing::{ApplicationBuilderExt as _, TauriFake};

    use super::configure;

    async fn desktop_app(fake: &TauriFake, dir: &std::path::Path) -> laravel::Application {
        let app = configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("DB_CONNECTION", "sqlite")
            .with_env("DATABASE_URL", sqlite_url_for_path(&dir.join("test.sqlite")))
            .with_tauri_fake(fake)
            .create();
        app.boot().await.unwrap();
        app.command("migrate --force").await.assert_successful();
        app
    }

    #[tokio::test]
    async fn completing_a_task_sends_a_native_notification() {
        let dir = tempfile::tempdir().unwrap();
        let fake = TauriFake::new().with_data_dir(dir.path());
        let app = desktop_app(&fake, dir.path()).await;

        app.post("/tasks").form([("title", "Ship the prototype")]).await.assert_redirect();
        app.get("/").await.assert_ok().assert_see("Ship the prototype");

        app.post("/tasks/4/toggle").await.assert_redirect();

        fake.assert_notified("Task completed");
    }

    #[tokio::test]
    async fn deleting_a_task_asks_for_native_confirmation() {
        let dir = tempfile::tempdir().unwrap();
        let fake = TauriFake::new().with_data_dir(dir.path());
        fake.script_confirm(false);
        fake.script_confirm(true);
        let app = desktop_app(&fake, dir.path()).await;

        app.post("/tasks/1/delete").await.assert_redirect();
        app.get("/").await.assert_see("native notification");

        app.post("/tasks/1/delete").await.assert_redirect();
        app.get("/").await.assert_dont_see("native notification");
    }
}
