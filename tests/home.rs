use laravel::process::{self, Invocation};
use laravel::testing::prelude::*;
use serde_json::Value;

fn without_trello() -> Application {
    app::testing::configure()
        .with_env("TRELLO_KEY", "")
        .with_env("TRELLO_TOKEN", "")
        .create()
}

#[laravel::test(app = without_trello)]
async fn home_puts_what_needs_me_first_and_whats_under_way_after(app: Application) {
    let _processes = process::fake()
        .with("gh api graphql *", |process: &Invocation| {
            let search = process
                .arguments()
                .iter()
                .map(|argument| argument.to_string_lossy().into_owned())
                .find(|argument| argument.starts_with("first="));

            let data = match search.as_deref() {
                Some(search) if search.contains("author:@me") => json!({
                    "first": { "nodes": [
                        pull(10, "Speed up the CI matrix", "DIRTY", Some("FAILURE")),
                        pull(11, "Use dynamic year in footer", "CLEAN", Some("SUCCESS")),
                        pull(12, "Waiting quietly", "BLOCKED", Some("PENDING")),
                    ] },
                    "second": { "nodes": [] },
                }),
                Some(_) => json!({
                    "first": { "nodes": [pull(343, "AC-184: Document expiration", "CLEAN", None)] },
                    "second": { "nodes": [] },
                }),
                None => json!({
                    "viewer": { "login": "techenby" },
                    "requested": { "nodes": [review(400)] },
                    "reviewed": { "nodes": [] },
                }),
            };

            process::result().output(json!({ "data": data }).to_string())
        })
        .with("jira issue list *", |process: &Invocation| {
            if process.arguments()[3].to_string_lossy().ends_with(r#""In Progress""#) {
                process::result().output(
                    json!([
                        issue("AC-184", "Define document expiration options", "BA Review"),
                        issue("AC-191", "Show email communications", "Blocked"),
                    ])
                    .to_string(),
                )
            } else {
                process::result().error_output("No result found").exit_code(1)
            }
        })
        .with(
            "solo processes list *",
            json!({ "ok": true, "data": { "processes": [
                { "id": 1, "name": "M: AC-184/#343", "kind": "agent", "projectId": 5, "projectName": "monorepo" },
            ] } })
            .to_string(),
        )
        .with(
            "solo agents list *",
            json!({ "ok": true, "data": { "agentTools": [{ "id": 3, "name": "Claude", "command": "claude", "enabled": true }] } })
                .to_string(),
        )
        .prevent_stray_processes();

    app.get("/")
        .await
        .assert_inertia()
        .component("Home")
        .has_count("attention", 4)
        .equals("attention.0.kind", "task")
        .equals("attention.0.label", "AC-191")
        .equals("attention.0.action.label", "Open in Jira")
        .equals("attention.1.label", "app #10")
        .equals(
            "attention.1.signal",
            json!({ "label": "Merge conflicts · Checks failing", "tone": "problem" }),
        )
        .equals("attention.1.action.label", "View checks")
        .equals("attention.1.author", Value::Null)
        .equals("attention.2.label", "app #400")
        .equals("attention.2.signal.label", "Review requested")
        .equals("attention.2.author", "someone")
        .equals("attention.3.label", "app #11")
        .equals(
            "attention.3.signal",
            json!({ "label": "Ready to merge", "tone": "ready" }),
        )
        .has_count("underway", 1)
        .equals("underway.0.key", "AC-184")
        .equals("underway.0.source", "jira")
        .equals("underway.0.pullRequests.0.number", 343)
        .equals("underway.0.agents.0.name", "M: AC-184/#343")
        .equals("notices", json!([]));
}

fn pull(number: u64, title: &str, merge_state: &str, checks: Option<&str>) -> Value {
    json!({
        "number": number,
        "title": title,
        "url": format!("https://github.com/acme/app/pull/{number}"),
        "isDraft": false,
        "updatedAt": "2026-12-08T10:00:00Z",
        "headRefName": format!("branch-{number}"),
        "mergeStateStatus": merge_state,
        "reviewDecision": null,
        "author": { "login": "techenby" },
        "repository": { "nameWithOwner": "acme/app" },
        "latestReviews": { "nodes": [] },
        "head": { "nodes": [{ "commit": { "statusCheckRollup": checks.map(|state| json!({ "state": state })) } }] },
    })
}

fn review(number: u64) -> Value {
    json!({
        "number": number,
        "title": format!("Pull request {number}"),
        "url": format!("https://github.com/acme/app/pull/{number}"),
        "isDraft": false,
        "updatedAt": "2026-12-08T10:00:00Z",
        "headRefOid": "head",
        "author": { "login": "someone" },
        "repository": { "nameWithOwner": "acme/app" },
        "reviews": { "nodes": [] },
        "commits": { "nodes": [] },
    })
}

fn issue(key: &str, summary: &str, status: &str) -> Value {
    json!({ "key": key, "fields": { "summary": summary, "status": { "name": status } } })
}
