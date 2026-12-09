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
        .with_env("SOLO_PROJECTS", "AC:monorepo, sunnyhome:sunny")
        .create()
}

#[laravel::test(app = without_trello)]
async fn tasks_list_my_jira_tickets_by_whether_theyre_started(app: Application) {
    let processes = fake_tools(json!([]), json!([]));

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
    let _processes = fake_tools(json!([]), json!([]));
    let _http = client::fake()
        .with(
            "api.trello.com/1/boards/abc123*",
            json!({
                "name": "SunnyHome",
                "shortLink": "abc123",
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
                    card(6, "---", "next"),
                ],
            }),
        )
        .with(
            "api.trello.com/1/boards/def456*",
            json!({ "name": "Uke or Puke", "shortLink": "def456", "url": "https://trello.com/b/def456/uke", "lists": [], "cards": [] }),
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
        .equals("trello.0.cards.0.agentProject", "sunny")
        .equals("trello.1.name", "Uke or Puke");
}

#[laravel::test(app = with_trello)]
async fn tasks_show_the_pull_requests_and_agents_that_name_them(app: Application) {
    let pulls = json!([
        pull(343, "AC-184: Let each program choose document expiration", "dev-branch"),
        pull(350, "Show email communications", "ac-191-email-communications"),
        pull(360, "AC-1840: Not this ticket", "ac-1840-other"),
    ]);
    let agents = json!([
        { "id": 1, "name": "M: AC-184/#343", "kind": "agent", "projectId": 5, "projectName": "monorepo" },
        { "id": 2, "name": "A: T-3/#307", "kind": "agent", "projectId": 42, "projectName": "sunny" },
        { "id": 3, "name": "Desktop", "kind": "command", "projectId": 47, "projectName": "ynava" },
    ]);
    let _processes = fake_tools(pulls, agents);
    let _http = client::fake().with(
        "api.trello.com/1/boards/*",
        json!({
            "name": "SunnyHome",
            "shortLink": "abc123",
            "url": "https://trello.com/b/abc123/sunnyhome",
            "lists": [{ "id": "doing", "name": "Doing" }],
            "cards": [card(3, "Newsletter opt-in", "doing")],
        }),
    );

    app.get("/tasks")
        .await
        .assert_inertia()
        .has_count("jira.inProgress.0.pullRequests", 1)
        .equals("jira.inProgress.0.pullRequests.0.number", 343)
        .equals(
            "jira.inProgress.0.agents",
            json!([{ "name": "M: AC-184/#343", "project": "monorepo", "tool": "Claude" }]),
        )
        .has_count("jira.inProgress.1.pullRequests", 1)
        .equals("jira.inProgress.1.pullRequests.0.number", 350)
        .has_count("jira.inProgress.1.agents", 0)
        .equals("trello.0.cards.0.key", "T-3")
        .has_count("trello.0.cards.0.pullRequests", 0)
        .equals(
            "trello.0.cards.0.agents",
            json!([{ "name": "A: T-3/#307", "project": "sunny", "tool": "Claude" }]),
        );
}

#[laravel::test]
async fn starting_an_agent_on_a_task_names_it_and_briefs_it(app: Application) {
    let processes = process::fake()
        .with(
            "solo projects list *",
            json!({ "ok": true, "data": { "projects": [
                { "id": 5, "workspaceId": 2, "name": "monorepo", "displayName": null },
            ] } })
            .to_string(),
        )
        .with("solo processes spawn *", json!({ "ok": true, "data": {} }).to_string())
        .prevent_stray_processes();

    app.post("/tasks/AC-184/agents")
        .from("/tasks")
        .form([
            ("agent_tool_id", "3"),
            ("source", "jira"),
            ("project", "Monorepo"),
            ("title", "Define document expiration options"),
            ("url", "https://vaniamgroup-team.atlassian.net/browse/AC-184"),
        ])
        .await
        .assert_redirect_back_without_errors();

    processes.assert_ran_where(|process| {
        let arguments: Vec<String> = process
            .arguments()
            .iter()
            .map(|argument| argument.to_string_lossy().into_owned())
            .collect();
        if process.program() != "solo" || arguments.get(1).map(String::as_str) != Some("spawn") {
            return false;
        }
        let prompt = &arguments[arguments.len() - 2];

        arguments[..8]
            == [
                "processes",
                "spawn",
                "--project-id",
                "5",
                "--kind",
                "agent",
                "--agent-tool-id",
                "3",
            ]
            && arguments[8..10] == ["--name", "A: AC-184"]
            && prompt.starts_with("Work on Jira ticket AC-184: Define document expiration options\n")
            && prompt.contains("https://vaniamgroup-team.atlassian.net/browse/AC-184")
            && prompt.contains(r#"branch whose name starts with "ac-184-""#)
            && prompt.contains(r#"rename this Solo process to "A: AC-184/#<pull request number>""#)
    });
}

#[laravel::test]
async fn starting_an_agent_in_a_project_solo_doesnt_have_sends_me_back(app: Application) {
    let processes = process::fake()
        .with(
            "solo projects list *",
            json!({ "ok": true, "data": { "projects": [] } }).to_string(),
        )
        .prevent_stray_processes();

    app.post("/tasks/AC-184/agents")
        .from("/tasks")
        .form([
            ("agent_tool_id", "3"),
            ("source", "jira"),
            ("project", "nowhere"),
            ("title", "Define document expiration options"),
            ("url", "https://vaniamgroup-team.atlassian.net/browse/AC-184"),
        ])
        .await
        .assert_redirect_back_with_errors(&["project"]);

    processes.assert_not_ran("solo processes spawn *");
}

#[laravel::test(app = without_trello)]
async fn tasks_still_show_when_jira_or_github_fail(app: Application) {
    let _processes = process::fake()
        .with(
            "jira issue list *",
            process::result()
                .error_output("You are not logged in. Run jira init.\n")
                .exit_code(1),
        )
        .with(
            "gh api graphql *",
            process::result()
                .error_output("gh: To get started, run: gh auth login")
                .exit_code(4),
        )
        .with(
            "solo processes list *",
            json!({ "ok": true, "data": { "processes": [] } }).to_string(),
        )
        .with(
            "solo agents list *",
            json!({ "ok": true, "data": { "agentTools": [] } }).to_string(),
        )
        .prevent_stray_processes();

    app.get("/tasks")
        .await
        .assert_inertia()
        .equals(
            "jira",
            json!({ "error": "Jira said: You are not logged in. Run jira init." }),
        )
        .equals("trello", Value::Null)
        .equals(
            "notices",
            json!(["GitHub said: gh: To get started, run: gh auth login"]),
        );
}

/// Fakes the `jira`, `gh` and `solo` CLIs: two Jira tickets in progress, these pull requests, and these processes.
fn fake_tools(pulls: Value, processes: Value) -> process::ProcessFake {
    let in_progress = json!([
        issue("AC-184", "Define document expiration options", "BA Review"),
        issue("AC-191", "Show email communications", "Blocked"),
    ]);

    process::fake()
        .with("jira issue list *", move |process: &Invocation| {
            let query = process.arguments()[3].to_string_lossy().into_owned();

            if query.ends_with(r#"statusCategory = "In Progress""#) {
                process::result().output(in_progress.to_string())
            } else {
                process::result()
                    .error_output("✗ No result found for given query in project \"AC\"")
                    .exit_code(1)
            }
        })
        .with(
            "gh api graphql *",
            json!({ "data": { "first": { "nodes": pulls }, "second": { "nodes": [] } } }).to_string(),
        )
        .with(
            "solo processes list *",
            json!({ "ok": true, "data": { "processes": processes } }).to_string(),
        )
        .with(
            "solo agents list *",
            json!({ "ok": true, "data": { "agentTools": [{ "id": 3, "name": "Claude", "enabled": true }] } })
                .to_string(),
        )
        .prevent_stray_processes()
}

fn pull(number: u64, title: &str, branch: &str) -> Value {
    json!({
        "number": number,
        "title": title,
        "url": format!("https://github.com/acme/monorepo/pull/{number}"),
        "isDraft": false,
        "updatedAt": "2026-12-08T10:00:00Z",
        "headRefName": branch,
        "mergeStateStatus": "CLEAN",
        "reviewDecision": null,
        "author": { "login": "someone" },
        "repository": { "nameWithOwner": "acme/monorepo" },
        "latestReviews": { "nodes": [] },
        "head": { "nodes": [] },
    })
}

fn issue(key: &str, summary: &str, status: &str) -> Value {
    json!({ "key": key, "fields": { "summary": summary, "status": { "name": status } } })
}

fn card(number: u64, name: &str, list: &str) -> Value {
    json!({ "name": name, "shortUrl": format!("https://trello.com/c/{number}"), "idShort": number, "idList": list })
}
