use laravel::http::client;
use laravel::process::{self, Invocation};
use laravel::testing::prelude::*;
use serde_json::Value;

fn without_trello() -> Application {
    app::testing::configure()
        .with_env("TRELLO_KEY", "")
        .with_env("TRELLO_TOKEN", "")
        .create()
}

fn with_trello() -> Application {
    app::testing::configure()
        .with_env("TRELLO_KEY", "key")
        .with_env("TRELLO_TOKEN", "token")
        .with_env("TRELLO_BOARDS", "abc123, def456")
        .create()
}

#[laravel::test(app = without_trello)]
async fn tasks_list_my_jira_tickets_by_whether_theyre_started(app: Application) {
    let processes = fake_jira();

    app.get("/tasks")
        .await
        .assert_inertia()
        .component("Tasks/Index")
        .has_count("jira.inProgress", 2)
        .equals("jira.inProgress.0.key", "AC-184")
        .equals("jira.inProgress.0.isBlocked", false)
        .equals(
            "jira.inProgress.0.url",
            "https://vaniamgroup-team.atlassian.net/browse/AC-184",
        )
        .equals("jira.inProgress.1.status", "Blocked")
        .equals("jira.inProgress.1.isBlocked", true)
        .has_count("jira.toDo", 0)
        .equals("trello", Value::Null);

    processes.assert_ran_where(|process| {
        process.program() == "jira"
            && process.arguments()[3] == r#"assignee = currentUser() AND statusCategory = "To Do""#
    });
}

#[laravel::test(app = with_trello)]
async fn tasks_list_the_open_unfinished_cards_on_my_trello_boards_in_column_order(app: Application) {
    let _processes = fake_jira();
    let _http = client::fake()
        .with(
            "api.trello.com/1/boards/abc123*",
            json!({
                "name": "SunnyHome",
                "url": "https://trello.com/b/abc123/sunnyhome",
                "lists": [
                    { "id": "doing", "name": "Doing" },
                    { "id": "next", "name": "Up next" },
                    { "id": "done", "name": "Done" },
                ],
                "cards": [
                    card(7, "Dark mode", "next"),
                    card(3, "Newsletter opt-in", "doing"),
                    card(9, "Archived list card", "archived"),
                    card(5, "Shipped already", "done"),
                ],
            }),
        )
        .with(
            "api.trello.com/1/boards/def456*",
            json!({ "name": "Uke or Puke", "url": "https://trello.com/b/def456/uke", "lists": [], "cards": [] }),
        );

    app.get("/tasks")
        .await
        .assert_inertia()
        .has_count("trello", 2)
        .equals("trello.0.name", "SunnyHome")
        .has_count("trello.0.cards", 2)
        .equals("trello.0.cards.0.number", 3)
        .equals("trello.0.cards.0.list", "Doing")
        .equals("trello.0.cards.1.name", "Dark mode")
        .equals("trello.1.name", "Uke or Puke");
}

fn fake_jira() -> process::ProcessFake {
    process::fake()
        .with("jira issue list *", |process: &Invocation| {
            let query = process.arguments()[3].to_string_lossy().into_owned();

            if query.ends_with(r#"statusCategory = "In Progress""#) {
                process::result().output(
                    json!([
                        issue("AC-184", "Define document expiration options", "BA Review"),
                        issue("AC-191", "Show email communications", "Blocked"),
                    ])
                    .to_string(),
                )
            } else {
                process::result()
                    .error_output("✗ No result found for given query in project \"AC\"")
                    .exit_code(1)
            }
        })
        .prevent_stray_processes()
}

fn issue(key: &str, summary: &str, status: &str) -> Value {
    json!({ "key": key, "fields": { "summary": summary, "status": { "name": status } } })
}

fn card(number: u64, name: &str, list: &str) -> Value {
    json!({ "name": name, "shortUrl": format!("https://trello.com/c/{number}"), "idShort": number, "idList": list })
}
