//! ynava: clients have repos and tasks, tasks come from Jira, and pull requests belong to a repo
//! and optionally a task (DX pull requests have no ticket).
//!
//! Runs as a web server (`cargo run`) or a native desktop app (`cargo run --bin desktop`).

pub mod jira;

use laravel::Application;
use laravel::container::Inject;
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Redirect, Request};
use laravel::routing::Params;
use laravel::session::Session;
use laravel::view::{View, data, view};
use laravel_rust_tauri::{Tauri, TauriServiceProvider};
use serde::Serialize;

use crate::jira::Jira;

/// The application shared by web mode, desktop mode and tests.
pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_providers(|providers| {
            providers.add(TauriServiceProvider);
        })
        .with_services(|app| {
            app.instance(Jira::cli());
        })
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_views(|views, _| {
            views.namespace("ynava", laravel::embed!("resources/views"));
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/", clients_index);
                route.post("/clients", store_client);
                route.get("/clients/{id}", show_client);
                route.post("/clients/{id}/delete", destroy_client);
                route.post("/clients/{id}/repos", store_repo);
                route.post("/clients/{id}/tasks", store_task);
                route.post("/clients/{id}/pull-requests", store_pull_request);
                route.post("/repos/{id}/delete", destroy_repo);
                route.post("/tasks/{id}/refresh", refresh_task);
                route.post("/tasks/{id}/delete", destroy_task);
                route.post("/pull-requests/{id}/delete", destroy_pull_request);
            });
        })
}

#[derive(Debug, Clone, Serialize)]
struct ClientSummary {
    id: i64,
    name: String,
    repo_count: i64,
    task_count: i64,
}

#[derive(Debug, Clone, Serialize)]
struct Repo {
    id: i64,
    full_name: String,
    name: String,
    url: String,
}

#[derive(Debug, Clone, Serialize)]
struct Task {
    id: i64,
    ticket_key: String,
    title: String,
    status: Option<String>,
    assignee: Option<String>,
    url: Option<String>,
    pull_requests: Vec<PullRequest>,
}

#[derive(Debug, Clone, Serialize)]
struct PullRequest {
    id: i64,
    number: i64,
    repo_name: String,
    url: String,
    #[serde(skip)]
    task_id: Option<i64>,
}

#[laravel::input]
struct ClientForm {
    name: String,
}

#[laravel::input]
struct RepoForm {
    full_name: String,
}

#[laravel::input]
struct TaskForm {
    ticket_key: String,
}

#[laravel::input]
struct PullRequestForm {
    repo_id: String,
    number: String,
    #[serde(default)]
    task_id: Option<String>,
}

/// The short repo name shown in lists: "monorepo" for "acme/monorepo".
fn short_name(full_name: &str) -> String {
    full_name.rsplit('/').next().unwrap_or(full_name).to_owned()
}

/// Accept "owner/name" or a pasted GitHub link.
fn normalize_repo(input: &str) -> Option<String> {
    let trimmed = input.trim().trim_end_matches('/').trim_end_matches(".git");
    let path = trimmed
        .strip_prefix("https://github.com/")
        .or_else(|| trimmed.strip_prefix("github.com/"))
        .unwrap_or(trimmed);
    let mut parts = path.split('/');
    let (owner, name) = (parts.next()?, parts.next()?);
    let valid = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
    };

    (valid(owner) && valid(name)).then(|| format!("{owner}/{name}"))
}

/// Ask the user in a native dialog on desktop; the web version has no confirmation step.
async fn confirmed(tauri: &Tauri, title: &str, message: &str) -> laravel::Result<bool> {
    if !tauri.is_desktop() {
        return Ok(true);
    }
    Ok(tauri.dialog().confirm(title, message).await?)
}

async fn client_exists(id: i64) -> laravel::Result<bool> {
    Ok(
        laravel::db::query!("SELECT COUNT(*) FROM clients WHERE id = {id}")
            .scalar::<i64>()
            .await?
            .unwrap_or(0)
            > 0,
    )
}

async fn clients_index(session: Session) -> laravel::Result<View> {
    let rows = laravel::db::query!(
        "SELECT clients.id, clients.name,
            (SELECT COUNT(*) FROM repos WHERE repos.client_id = clients.id) AS repo_count,
            (SELECT COUNT(*) FROM tasks WHERE tasks.client_id = clients.id) AS task_count
         FROM clients ORDER BY clients.name"
    )
    .select()
    .await?;

    let clients = rows
        .into_iter()
        .map(|row| {
            Ok(ClientSummary {
                id: row.try_get("id")?,
                name: row.try_get("name")?,
                repo_count: row.try_get("repo_count")?,
                task_count: row.try_get("task_count")?,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    let flash: Option<String> = session.get("flash");
    let error: Option<String> = session.get("error");
    let csrf_token = laravel::session::csrf_token()?;

    Ok(view(
        "ynava::clients.index",
        data! { clients, flash, error, csrf_token },
    ))
}

async fn store_client(session: Session, request: Request) -> laravel::Result<Redirect> {
    let form: ClientForm = request.parse()?;
    let name = form.name.trim().to_owned();

    if name.is_empty() {
        session.flash("error", "Enter a client name.");
        return Ok(Redirect::to("/"));
    }

    let existing = laravel::db::query!("SELECT id FROM clients WHERE name = {name}")
        .scalar::<i64>()
        .await?;
    if let Some(id) = existing {
        return Ok(Redirect::to(format!("/clients/{id}")));
    }

    let inserted = laravel::db::query!("INSERT INTO clients (name) VALUES ({name})")
        .insert()
        .await?;
    let id = inserted.last_insert_id()?.unwrap_or_default();

    Ok(Redirect::to(format!("/clients/{id}")))
}

async fn show_client(Params(id): Params<i64>, session: Session) -> laravel::Result<View> {
    let Some(client) = laravel::db::query!("SELECT name FROM clients WHERE id = {id}")
        .select_one()
        .await?
    else {
        laravel::abort!(404);
    };
    let client_name: String = client.try_get("name")?;

    let repos = laravel::db::query!(
        "SELECT id, full_name FROM repos WHERE client_id = {id} ORDER BY full_name"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| {
        let full_name: String = row.try_get("full_name")?;
        Ok(Repo {
            id: row.try_get("id")?,
            name: short_name(&full_name),
            url: format!("https://github.com/{full_name}"),
            full_name,
        })
    })
    .collect::<laravel::Result<Vec<_>>>()?;

    let pull_requests = laravel::db::query!(
        "SELECT pull_requests.id, pull_requests.number, pull_requests.task_id, repos.full_name
         FROM pull_requests JOIN repos ON repos.id = pull_requests.repo_id
         WHERE repos.client_id = {id}
         ORDER BY repos.full_name, pull_requests.number"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| {
        let full_name: String = row.try_get("full_name")?;
        let number: i64 = row.try_get("number")?;
        Ok(PullRequest {
            id: row.try_get("id")?,
            number,
            repo_name: short_name(&full_name),
            url: format!("https://github.com/{full_name}/pull/{number}"),
            task_id: row.try_get("task_id")?,
        })
    })
    .collect::<laravel::Result<Vec<_>>>()?;

    let tasks = laravel::db::query!(
        "SELECT id, ticket_key, title, status, assignee, url FROM tasks WHERE client_id = {id} ORDER BY id DESC"
    )
    .select()
    .await?
    .into_iter()
    .map(|row| {
        let task_id: i64 = row.try_get("id")?;
        Ok(Task {
            id: task_id,
            ticket_key: row.try_get("ticket_key")?,
            title: row.try_get("title")?,
            status: row.try_get("status")?,
            assignee: row.try_get("assignee")?,
            url: row.try_get("url")?,
            pull_requests: pull_requests
                .iter()
                .filter(|pr| pr.task_id == Some(task_id))
                .cloned()
                .collect(),
        })
    })
    .collect::<laravel::Result<Vec<_>>>()?;

    let dx_pull_requests: Vec<PullRequest> = pull_requests
        .into_iter()
        .filter(|pr| pr.task_id.is_none())
        .collect();

    let flash: Option<String> = session.get("flash");
    let error: Option<String> = session.get("error");
    let csrf_token = laravel::session::csrf_token()?;

    Ok(view(
        "ynava::clients.show",
        data! { id, client_name, repos, tasks, dx_pull_requests, flash, error, csrf_token },
    ))
}

async fn destroy_client(
    Params(id): Params<i64>,
    tauri: Inject<Tauri>,
    session: Session,
) -> laravel::Result<Redirect> {
    let message = "Delete this client with all of its repos, tasks and pull requests?";
    if !confirmed(&tauri, "Delete client", message).await? {
        return Ok(Redirect::to(format!("/clients/{id}")));
    }

    laravel::db::query!("DELETE FROM clients WHERE id = {id}")
        .delete()
        .await?;

    session.flash("flash", "Client deleted.");
    Ok(Redirect::to("/"))
}

async fn store_repo(
    Params(id): Params<i64>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let back = Redirect::to(format!("/clients/{id}"));
    if !client_exists(id).await? {
        laravel::abort!(404);
    }

    let form: RepoForm = request.parse()?;
    let Some(full_name) = normalize_repo(&form.full_name) else {
        session.flash(
            "error",
            "Enter the repo as owner/name, e.g. acme/monorepo.",
        );
        return Ok(back);
    };

    let taken = laravel::db::query!("SELECT COUNT(*) FROM repos WHERE full_name = {full_name}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    if taken > 0 {
        session.flash("error", format!("{full_name} is already added."));
        return Ok(back);
    }

    laravel::db::query!("INSERT INTO repos (client_id, full_name) VALUES ({id}, {full_name})")
        .insert()
        .await?;

    Ok(back)
}

async fn destroy_repo(Params(id): Params<i64>, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let Some(client_id) = laravel::db::query!("SELECT client_id FROM repos WHERE id = {id}")
        .scalar::<i64>()
        .await?
    else {
        return Ok(Redirect::to("/"));
    };

    if confirmed(
        &tauri,
        "Remove repo",
        "Remove this repo and its pull requests?",
    )
    .await?
    {
        laravel::db::query!("DELETE FROM repos WHERE id = {id}")
            .delete()
            .await?;
    }

    Ok(Redirect::to(format!("/clients/{client_id}")))
}

async fn store_task(
    Params(id): Params<i64>,
    jira: Inject<Jira>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let back = Redirect::to(format!("/clients/{id}"));
    if !client_exists(id).await? {
        laravel::abort!(404);
    }

    let form: TaskForm = request.parse()?;
    let Some(key) = jira::normalize_key(&form.ticket_key) else {
        session.flash(
            "error",
            "Enter a ticket number like ABC-123, or paste the Jira link.",
        );
        return Ok(back);
    };

    let taken = laravel::db::query!("SELECT COUNT(*) FROM tasks WHERE ticket_key = {key}")
        .scalar::<i64>()
        .await?
        .unwrap_or(0);
    if taken > 0 {
        session.flash("error", format!("{key} is already added."));
        return Ok(back);
    }

    let ticket = match jira.ticket(&key).await {
        Ok(ticket) => ticket,
        Err(message) => {
            session.flash("error", message);
            return Ok(back);
        }
    };

    let (title, status, assignee, url) = (ticket.title, ticket.status, ticket.assignee, ticket.url);
    laravel::db::query!(
        "INSERT INTO tasks (client_id, ticket_key, title, status, assignee, url)
         VALUES ({id}, {key}, {title}, {status}, {assignee}, {url})"
    )
    .insert()
    .await?;

    session.flash("flash", format!("Added {key}."));
    Ok(back)
}

async fn refresh_task(
    Params(id): Params<i64>,
    jira: Inject<Jira>,
    session: Session,
) -> laravel::Result<Redirect> {
    let Some(task) = laravel::db::query!("SELECT client_id, ticket_key FROM tasks WHERE id = {id}")
        .select_one()
        .await?
    else {
        return Ok(Redirect::to("/"));
    };
    let client_id: i64 = task.try_get("client_id")?;
    let key: String = task.try_get("ticket_key")?;

    match jira.ticket(&key).await {
        Ok(ticket) => {
            let (title, status, assignee, url) =
                (ticket.title, ticket.status, ticket.assignee, ticket.url);
            laravel::db::query!(
                "UPDATE tasks SET title = {title}, status = {status}, assignee = {assignee}, url = {url} WHERE id = {id}"
            )
            .update()
            .await?;
            session.flash("flash", format!("Updated {key} from Jira."));
        }
        Err(message) => session.flash("error", message),
    }

    Ok(Redirect::to(format!("/clients/{client_id}")))
}

async fn destroy_task(Params(id): Params<i64>, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let Some(client_id) = laravel::db::query!("SELECT client_id FROM tasks WHERE id = {id}")
        .scalar::<i64>()
        .await?
    else {
        return Ok(Redirect::to("/"));
    };

    let message = "Remove this task? Its pull requests will move to “No ticket”.";
    if confirmed(&tauri, "Remove task", message).await? {
        laravel::db::query!("DELETE FROM tasks WHERE id = {id}")
            .delete()
            .await?;
    }

    Ok(Redirect::to(format!("/clients/{client_id}")))
}

async fn store_pull_request(
    Params(id): Params<i64>,
    session: Session,
    request: Request,
) -> laravel::Result<Redirect> {
    let back = Redirect::to(format!("/clients/{id}"));
    let form: PullRequestForm = request.parse()?;

    let number = form
        .number
        .trim()
        .trim_start_matches('#')
        .parse::<i64>()
        .ok()
        .filter(|n| *n > 0);
    let Some(number) = number else {
        session.flash("error", "Enter the pull request number, e.g. 482.");
        return Ok(back);
    };

    // The repo and the task must both belong to this client.
    let repo_id = form.repo_id.trim().parse::<i64>().ok();
    let repo_ok = match repo_id {
        Some(repo_id) => {
            laravel::db::query!(
                "SELECT COUNT(*) FROM repos WHERE id = {repo_id} AND client_id = {id}"
            )
            .scalar::<i64>()
            .await?
            .unwrap_or(0)
                > 0
        }
        None => false,
    };
    let Some(repo_id) = repo_id.filter(|_| repo_ok) else {
        session.flash("error", "Pick one of this client's repos.");
        return Ok(back);
    };

    let task_id = form
        .task_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let task_id = match task_id {
        None => None,
        Some(value) => {
            let task_id = value.parse::<i64>().ok();
            let task_ok = match task_id {
                Some(task_id) => {
                    laravel::db::query!(
                        "SELECT COUNT(*) FROM tasks WHERE id = {task_id} AND client_id = {id}"
                    )
                    .scalar::<i64>()
                    .await?
                    .unwrap_or(0)
                        > 0
                }
                None => false,
            };
            if !task_ok {
                session.flash("error", "Pick one of this client's tasks, or “No ticket”.");
                return Ok(back);
            }
            task_id
        }
    };

    let taken = laravel::db::query!(
        "SELECT COUNT(*) FROM pull_requests WHERE repo_id = {repo_id} AND number = {number}"
    )
    .scalar::<i64>()
    .await?
    .unwrap_or(0);
    if taken > 0 {
        session.flash("error", format!("Pull request #{number} is already added."));
        return Ok(back);
    }

    laravel::db::query!(
        "INSERT INTO pull_requests (repo_id, task_id, number) VALUES ({repo_id}, {task_id}, {number})"
    )
    .insert()
    .await?;

    Ok(back)
}

async fn destroy_pull_request(Params(id): Params<i64>) -> laravel::Result<Redirect> {
    let client_id = laravel::db::query!(
        "SELECT repos.client_id FROM pull_requests JOIN repos ON repos.id = pull_requests.repo_id
         WHERE pull_requests.id = {id}"
    )
    .scalar::<i64>()
    .await?;

    laravel::db::query!("DELETE FROM pull_requests WHERE id = {id}")
        .delete()
        .await?;

    Ok(Redirect::to(client_id.map_or_else(
        || "/".to_owned(),
        |client_id| format!("/clients/{client_id}"),
    )))
}

#[cfg(test)]
mod tests {
    use laravel::testing::{MakesConsoleRequests as _, MakesHttpRequests as _};
    use laravel_rust_tauri::storage::sqlite_url_for_path;
    use laravel_rust_tauri::testing::{ApplicationBuilderExt as _, TauriFake};

    use super::configure;
    use crate::jira::{Jira, Ticket};

    fn ticket(key: &str, title: &str) -> Ticket {
        Ticket {
            key: key.to_owned(),
            title: title.to_owned(),
            status: Some("In Progress".to_owned()),
            assignee: Some("Andy Swick".to_owned()),
            url: Some(format!("https://acme.atlassian.net/browse/{key}")),
        }
    }

    /// A desktop-mode app with Acme (client 1) and its monorepo (repo 1).
    async fn app_with_acme(fake: &TauriFake, dir: &std::path::Path) -> laravel::Application {
        let jira = Jira::fake([ticket("ABC-123", "Attendees can download their badge")]);
        let app = configure()
            .for_testing(env!("CARGO_MANIFEST_DIR"))
            .with_env("DB_CONNECTION", "sqlite")
            .with_env(
                "DATABASE_URL",
                sqlite_url_for_path(&dir.join("test.sqlite")),
            )
            .with_tauri_fake(fake)
            .with_services(move |app| {
                app.instance(jira.clone());
            })
            .create();
        app.boot().await.unwrap();
        app.command("migrate --force").await.assert_successful();

        app.post("/clients")
            .form([("name", "Acme")])
            .await
            .assert_redirect();
        app.post("/clients/1/repos")
            .form([("full_name", "https://github.com/acme/monorepo")])
            .await
            .assert_redirect();
        app
    }

    #[tokio::test]
    async fn adding_a_ticket_number_pulls_the_task_from_jira() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with_acme(&TauriFake::new(), dir.path()).await;

        app.post("/clients/1/tasks")
            .form([("ticket_key", "abc-123")])
            .await
            .assert_redirect();
        app.post("/clients/1/tasks")
            .form([("ticket_key", "ABC-999")])
            .await
            .assert_redirect();

        app.get("/clients/1")
            .await
            .assert_ok()
            .assert_see("ABC-123")
            .assert_see("Attendees can download their badge")
            .assert_see("In Progress")
            .assert_dont_see("ABC-999");
    }

    #[tokio::test]
    async fn pull_requests_belong_to_a_task_or_to_no_ticket() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with_acme(&TauriFake::new(), dir.path()).await;
        app.post("/clients/1/tasks")
            .form([("ticket_key", "ABC-123")])
            .await
            .assert_redirect();

        app.post("/clients/1/pull-requests")
            .form([("repo_id", "1"), ("number", "#482"), ("task_id", "1")])
            .await
            .assert_redirect();
        app.post("/clients/1/pull-requests")
            .form([("repo_id", "1"), ("number", "17"), ("task_id", "")])
            .await
            .assert_redirect();

        app.get("/clients/1")
            .await
            .assert_ok()
            .assert_see("https://github.com/acme/monorepo/pull/482")
            .assert_see_in_order(&["ABC-123", "#482", "No ticket", "#17"]);
    }

    #[tokio::test]
    async fn a_pull_request_cannot_use_another_clients_repo() {
        let dir = tempfile::tempdir().unwrap();
        let app = app_with_acme(&TauriFake::new(), dir.path()).await;
        app.post("/clients")
            .form([("name", "Other client")])
            .await
            .assert_redirect();

        app.post("/clients/2/pull-requests")
            .form([("repo_id", "1"), ("number", "5")])
            .await
            .assert_redirect();

        app.get("/clients/1").await.assert_dont_see("/pull/5");
    }

    #[tokio::test]
    async fn deleting_a_client_asks_first_and_removes_its_repos_and_tasks() {
        let dir = tempfile::tempdir().unwrap();
        let fake = TauriFake::new();
        fake.script_confirm(false);
        fake.script_confirm(true);
        let app = app_with_acme(&fake, dir.path()).await;

        app.post("/clients/1/delete").await.assert_redirect();
        app.get("/").await.assert_see(r#"href="/clients/1""#);

        app.post("/clients/1/delete").await.assert_redirect();
        app.get("/").await.assert_dont_see(r#"href="/clients/1""#);
        let repos = app
            .scope(async || {
                laravel::db::query!("SELECT COUNT(*) FROM repos")
                    .scalar::<i64>()
                    .await
            })
            .await
            .unwrap()
            .unwrap();
        assert_eq!(repos, 0);
    }
}
