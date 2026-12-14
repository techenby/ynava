use app::models::{Author, Kind, ReviewReply, ReviewThread, Side, Status};
use laravel::model::create;
use laravel::process::{self, Invocation, ProcessFake};
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn drafts_go_to_the_agent_already_working_on_the_pull_request(app: Application) {
    let question = create!(ReviewThread::factory() {
        number: 12_u64,
        path: "src/app.rs",
        line: 14_u32,
        kind: Kind::Question,
        body: "Why before the migrations?",
    })
    .await
    .unwrap();
    let comment = create!(ReviewThread::factory() { number: 12_u64, body: "Rename this" })
        .await
        .unwrap();
    let range = create!(ReviewThread::factory() {
        number: 12_u64,
        side: Side::Left,
        start_line: 3_u32,
        line: 9_u32,
        body: "Why remove these?",
    })
    .await
    .unwrap();
    let elsewhere = create!(ReviewThread::factory() { number: 13_u64 }).await.unwrap();
    let processes = solo(
        pull_request("techenby", "techenby/ynava"),
        &[(257, "A: #12", "running"), (258, "A: #120", "running")],
    );

    app.post("/pull-requests/techenby/ynava/12/sent-threads")
        .from("/pull-requests/techenby/ynava/12")
        .json(json!({}))
        .await
        .assert_redirect_back_without_errors();

    processes.assert_not_ran("solo processes spawn *");
    processes.assert_ran_where(|process| {
        let arguments = arguments(process);
        let Some(prompt) = arguments.get(4) else { return false };

        arguments[..4] == ["processes", "input", "257", "--text"]
            && prompt.contains("Review from ynava on techenby/ynava#12: Keep data in SQLite")
            && prompt.contains("This pull request is yours to change.")
            && prompt.contains(&format!(
                "[{}] Question on src/app.rs, line 14. Answer at ",
                question.id
            ))
            && prompt.contains(&format!(
                "/api/review-threads/{}/replies\nWhy before the migrations?",
                question.id
            ))
            && prompt.contains(&format!("[{}] Comment on src/app.rs, line 1. Answer at ", comment.id))
            && prompt.contains(&format!(
                "[{}] Comment on src/app.rs, lines 3–9 of the old file, which this pull request removes. Answer at ",
                range.id
            ))
    });

    app.assert_database_has(
        "review_threads",
        json!({ "id": question.id, "status": "sent", "sent_to": "A: #12" }),
    )
    .await;
    app.assert_database_has("review_threads", json!({ "id": comment.id, "status": "sent" }))
        .await;
    app.assert_database_has(
        "review_threads",
        json!({ "id": elsewhere.id, "status": "draft", "sent_to": null }),
    )
    .await;
}

#[laravel::test]
async fn drafts_start_a_new_agent_that_only_explains_a_teammates_pull_request(app: Application) {
    let thread = create!(ReviewThread::factory() { repository: "acme/app", number: 12_u64 })
        .await
        .unwrap();
    let processes = solo(pull_request("someone", "acme/app"), &[]);

    app.post("/pull-requests/acme/app/12/sent-threads")
        .from("/pull-requests/acme/app/12")
        .json(json!({ "agent_tool_id": 3 }))
        .await
        .assert_redirect_back_without_errors();

    processes.assert_ran_where(|process| {
        let arguments = arguments(process);
        if arguments.len() < 12 {
            return false;
        }

        arguments[..10]
            == [
                "processes",
                "spawn",
                "--project-id",
                "47",
                "--kind",
                "agent",
                "--agent-tool-id",
                "3",
                "--name",
                "A: #12",
            ]
            && arguments[11].contains("belongs to someone else, so don't change, commit or push anything")
    });
    app.assert_database_has(
        "review_threads",
        json!({ "id": thread.id, "status": "sent", "sent_to": "A: #12" }),
    )
    .await;
}

#[laravel::test]
async fn a_new_agent_needs_to_be_picked(app: Application) {
    let thread = create!(ReviewThread::factory() { number: 12_u64 }).await.unwrap();
    let processes = solo(pull_request("techenby", "techenby/ynava"), &[]);

    app.post("/pull-requests/techenby/ynava/12/sent-threads")
        .from("/pull-requests/techenby/ynava/12")
        .await
        .assert_redirect_back_with_errors(&["agent_tool_id"]);

    processes.assert_not_ran("solo processes spawn *");
    app.assert_database_has("review_threads", json!({ "id": thread.id, "status": "draft" }))
        .await;
}

#[laravel::test]
async fn sent_threads_arent_sent_again(app: Application) {
    create!(ReviewThread::factory() { number: 12_u64, status: Status::Sent, sent_to: "A: #12" })
        .await
        .unwrap();
    let processes = solo(
        pull_request("techenby", "techenby/ynava"),
        &[(257, "A: #12", "running")],
    );

    app.post("/pull-requests/techenby/ynava/12/sent-threads")
        .from("/pull-requests/techenby/ynava/12")
        .await
        .assert_redirect_back_with_errors(&["threads"]);

    processes.assert_not_ran("solo processes input *");
}

#[laravel::test]
async fn the_page_says_which_agent_drafts_would_go_to(app: Application) {
    let _processes = solo(
        pull_request("techenby", "techenby/ynava"),
        &[(257, "A: #12", "running")],
    );

    app.get("/pull-requests/techenby/ynava/12")
        .await
        .assert_inertia()
        .missing("reviewer")
        .load_deferred_props()
        .await
        .equals("reviewer.project", "ynava")
        .equals("reviewer.agent", "A: #12")
        .equals("reviewer.agentIsRunning", true)
        .equals("reviewer.agentTools.0.name", "Claude");
}

#[laravel::test]
async fn follow_ups_go_with_the_conversation_so_far(app: Application) {
    let thread = create!(ReviewThread::factory() {
        number: 12_u64,
        kind: Kind::Question,
        body: "Why port 8765?",
        status: Status::Answered,
        sent_to: "A: #12",
        resolved_at: laravel::now(),
    })
    .await
    .unwrap();
    create!(ReviewReply::factory() { review_thread: &thread, body: "It stays clear of 8000." })
        .await
        .unwrap();
    create!(ReviewReply::factory() {
        review_thread: &thread,
        author: Author::Me,
        body: "Is 8000 ever taken?",
        sent_at: laravel::now(),
    })
    .await
    .unwrap();
    create!(ReviewReply::factory() { review_thread: &thread, body: "Yes, by npm run dev." })
        .await
        .unwrap();
    let follow_up = create!(ReviewReply::factory() {
        review_thread: &thread,
        author: Author::Me,
        body: "Could it be a constant?",
    })
    .await
    .unwrap();
    let processes = solo(
        pull_request("techenby", "techenby/ynava"),
        &[(257, "A: #12", "running")],
    );

    app.post("/pull-requests/techenby/ynava/12/sent-threads")
        .from("/pull-requests/techenby/ynava/12")
        .await
        .assert_redirect_back_without_errors();

    processes.assert_ran_where(|process| {
        let arguments = arguments(process);
        let Some(prompt) = arguments.get(4) else { return false };

        arguments[..3] == ["processes", "input", "257"]
            && prompt.contains(&format!(
                "[{}] Follow-up on the Question on src/app.rs, line 1. Answer at ",
                thread.id
            ))
            && prompt.contains(
                "I wrote: Why port 8765?\nYou answered: It stays clear of 8000.\nI replied: Is 8000 ever taken?\n\
                 You answered: Yes, by npm run dev.\nNow I'm asking: Could it be a constant?",
            )
    });
    app.assert_database_has(
        "review_threads",
        json!({ "id": thread.id, "status": "sent", "resolved_at": null }),
    )
    .await;
    app.assert_database_missing("review_replies", json!({ "id": follow_up.id, "sent_at": null }))
        .await;
}

#[laravel::test]
async fn drafts_wake_the_pull_requests_stopped_agent_rather_than_starting_another(app: Application) {
    let thread = create!(ReviewThread::factory() { number: 12_u64 }).await.unwrap();
    let processes = solo(
        pull_request("techenby", "techenby/ynava"),
        &[
            (250, "A: AC-30/#12", "stopped"),
            (258, "A: AC-30/AC-190/#12", "stopped"),
            (260, "A: #120", "running"),
        ],
    );

    app.post("/pull-requests/techenby/ynava/12/sent-threads")
        .from("/pull-requests/techenby/ynava/12")
        .await
        .assert_redirect_back_without_errors();

    processes
        .assert_not_ran("solo processes spawn *")
        .assert_not_ran("solo processes start 250 --json")
        .assert_ran("solo processes start 258 --json")
        .assert_ran_where(|process| {
            arguments(process).get(..3) == Some(&["processes", "input", "258"].map(String::from)[..])
        });
    app.assert_database_has(
        "review_threads",
        json!({ "id": thread.id, "status": "sent", "sent_to": "A: AC-30/AC-190/#12" }),
    )
    .await;
}

#[laravel::test]
async fn a_running_agent_is_picked_over_a_stopped_one(app: Application) {
    create!(ReviewThread::factory() { number: 12_u64 }).await.unwrap();
    let processes = solo(
        pull_request("techenby", "techenby/ynava"),
        &[(250, "A: #12", "running"), (258, "A: AC-30/#12", "stopped")],
    );

    app.post("/pull-requests/techenby/ynava/12/sent-threads")
        .from("/pull-requests/techenby/ynava/12")
        .await
        .assert_redirect_back_without_errors();

    processes
        .assert_not_ran("solo processes start *")
        .assert_ran_where(|process| {
            arguments(process).get(..3) == Some(&["processes", "input", "250"].map(String::from)[..])
        });
}

#[laravel::test]
async fn the_page_says_when_the_agent_would_be_started_again(app: Application) {
    let _processes = solo(
        pull_request("techenby", "techenby/ynava"),
        &[(258, "A: AC-30/#12", "stopped")],
    );

    app.get("/pull-requests/techenby/ynava/12")
        .await
        .assert_inertia()
        .load_deferred_props()
        .await
        .equals("reviewer.agent", "A: AC-30/#12")
        .equals("reviewer.agentIsRunning", false);
}

/// Fakes `gh` answering for the pull request, and Solo with the ynava project whose folder is the repo, with these
/// agents in it, each running or stopped.
fn solo(pull_request: Value, agents: &[(u64, &str, &str)]) -> ProcessFake {
    let processes: Vec<Value> = agents
        .iter()
        .map(|(id, name, status)| json!({ "id": id, "name": name, "kind": "agent", "status": status, "projectId": 47 }))
        .collect();
    let repository = pull_request["url"]
        .as_str()
        .unwrap()
        .trim_end_matches("/pull/12")
        .to_owned();

    process::fake()
        .with("gh pr view *", process::result().output(pull_request.to_string()))
        .with("gh api *", process::result().output("[[]]"))
        .with(
            "solo projects list *",
            response(json!({ "projects": [
                { "id": 47, "workspaceId": 1, "name": "ynava", "path": "/Users/techenby/Sites/ynava" },
            ] })),
        )
        .with("solo processes list *", response(json!({ "processes": processes })))
        .with(
            "solo agents list *",
            response(json!({ "agentTools": [{ "id": 3, "name": "Claude", "command": "claude", "enabled": true }] })),
        )
        .with("solo processes input *", response(json!({})))
        .with("solo processes start *", response(json!({})))
        .with("solo processes output *", response(json!({ "text": "❯" })))
        .with("solo processes spawn *", response(json!({})))
        .with("git -C /Users/techenby/Sites/ynava *", format!("{repository}.git\n"))
        .prevent_stray_processes()
}

fn pull_request(author: &str, repository: &str) -> Value {
    json!({
        "number": 12,
        "title": "Keep data in SQLite",
        "url": format!("https://github.com/{repository}/pull/12"),
        "author": { "login": author },
        "isDraft": false,
        "headRefOid": "head",
        "headRefName": "sqlite",
        "baseRefName": "main",
        "additions": 2,
        "deletions": 1,
    })
}

fn response(data: Value) -> String {
    json!({ "ok": true, "data": data }).to_string()
}

fn arguments(process: &Invocation) -> Vec<String> {
    process
        .arguments()
        .iter()
        .map(|argument| argument.to_string_lossy().into_owned())
        .collect()
}
