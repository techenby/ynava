use app::models::{ReviewReply, ReviewThread, ViewedFile};
use laravel::model::create;
use laravel::process::{self, Invocation};
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;

#[laravel::test]
async fn reviews_list_requested_and_updated_pull_requests(app: Application) {
    let reviews = json!({
        "viewer": { "login": "techenby" },
        "requested": { "nodes": [
            review(1, "2026-12-08T10:00:00Z", &[("techenby", "old")], &[OLD, HEAD]),
        ] },
        "reviewed": { "nodes": [
            review(1, "2026-12-08T10:00:00Z", &[("techenby", "old")], &[OLD, HEAD]),
            review(2, "2026-12-08T12:00:00Z", &[("techenby", "old"), ("someone", "head")], &[OLD, HEAD]),
            review(3, "2026-12-08T13:00:00Z", &[("techenby", "head")], &[OLD, HEAD]),
        ] },
    });
    let _processes = github(reviews, no_own_pull_requests());

    app.get("/pull-requests")
        .await
        .assert_inertia()
        .component("PullRequests/Index")
        .has_count("reviews", 2)
        .equals("reviews.0.number", 2)
        .equals("reviews.0.reason", "updated")
        .equals(
            "reviews.0.reviewUrl",
            "https://github.com/acme/app/pull/2/files/old..head",
        )
        .equals("reviews.1.number", 1)
        .equals("reviews.1.reason", "requested")
        .equals(
            "reviews.1.reviewUrl",
            "https://github.com/acme/app/pull/1/files/old..head",
        );
}

#[laravel::test]
async fn reviews_skip_merges_and_my_own_commits_since_my_review(app: Application) {
    let mine = ("mine", "techenby", 1);
    let merge = ("merge", "someone", 2);
    let reviews = json!({
        "viewer": { "login": "techenby" },
        "requested": { "nodes": [] },
        "reviewed": { "nodes": [
            review(1, "2026-12-08T10:00:00Z", &[("techenby", "old")], &[OLD, merge]),
            review(2, "2026-12-08T11:00:00Z", &[("techenby", "old")], &[OLD, mine]),
            review(3, "2026-12-08T12:00:00Z", &[("techenby", "old")], &[OLD, mine, HEAD, merge]),
            review(4, "2026-12-08T13:00:00Z", &[("techenby", "rewritten")], &[OLD, HEAD]),
        ] },
    });
    let _processes = github(reviews, no_own_pull_requests());

    app.get("/pull-requests")
        .await
        .assert_inertia()
        .has_count("reviews", 2)
        .equals("reviews.0.number", 4)
        .equals("reviews.1.number", 3)
        .equals(
            "reviews.1.reviewUrl",
            "https://github.com/acme/app/pull/3/files/old..merge",
        );
}

#[laravel::test]
async fn own_pull_requests_list_mine_and_my_personal_repos_with_their_status(app: Application) {
    app.travel_to("2026-12-08T12:00:00Z".parse::<Timestamp>().unwrap());

    let own = json!({
        "first": { "nodes": [
            own(1, "2026-12-08T09:00:00Z", Own { merge_state: "DIRTY", checks: Some("FAILURE"), ..Own::default() }),
            own(2, "2026-12-08T10:00:00Z", Own { review: Some("CHANGES_REQUESTED"), approvals: 1, ..Own::default() }),
        ] },
        "second": { "nodes": [
            own(2, "2026-12-08T10:00:00Z", Own { review: Some("CHANGES_REQUESTED"), approvals: 1, ..Own::default() }),
            own(3, "2026-12-08T11:00:00Z", Own { checks: Some("SUCCESS"), approvals: 2, ..Own::default() }),
            own(4, "2026-12-07T11:00:00Z", Own { draft: true, checks: Some("PENDING"), ..Own::default() }),
        ] },
    });
    let processes = github(no_reviews(), own);

    app.get("/pull-requests")
        .await
        .assert_inertia()
        .has_count("ownPullRequests", 4)
        .equals("ownPullRequests.0.number", 3)
        .equals(
            "ownPullRequests.0.statuses",
            json!([
                { "label": "2 approvals", "tone": "neutral" },
                { "label": "Ready to merge", "tone": "ready" },
            ]),
        )
        .equals(
            "ownPullRequests.1.statuses",
            json!([
                { "label": "Changes requested", "tone": "problem" },
            ]),
        )
        .equals(
            "ownPullRequests.2.statuses",
            json!([
                { "label": "Merge conflicts", "tone": "problem" },
                { "label": "Checks failing", "tone": "problem" },
            ]),
        )
        .equals(
            "ownPullRequests.3.statuses",
            json!([
                { "label": "Draft", "tone": "neutral" },
                { "label": "Checks running", "tone": "neutral" },
            ]),
        );

    processes.assert_ran_where(|process| {
        let arguments = process.arguments();

        arguments
            .iter()
            .any(|argument| argument == "first=is:pr is:open archived:false author:@me updated:>=2026-11-08")
            && arguments
                .iter()
                .any(|argument| argument == "second=is:pr is:open archived:false user:techenby updated:>=2026-11-08")
    });
}

#[laravel::test]
async fn one_failing_github_search_leaves_the_other_section(app: Application) {
    let _processes = process::fake()
        .with("gh api graphql *", |process: &Invocation| {
            let is_own = process.arguments().iter().any(|argument| {
                argument
                    .to_string_lossy()
                    .starts_with("first=is:pr is:open archived:false author:@me")
            });

            if is_own {
                process::result().output(json!({ "data": no_own_pull_requests() }).to_string())
            } else {
                process::result()
                    .error_output("HTTP 502: Bad Gateway (https://api.github.com/graphql)")
                    .exit_code(1)
            }
        })
        .prevent_stray_processes();

    app.get("/pull-requests")
        .await
        .assert_inertia()
        .equals(
            "reviews",
            json!({ "error": "GitHub said: HTTP 502: Bad Gateway (https://api.github.com/graphql)" }),
        )
        .has_count("ownPullRequests", 0);
}

#[laravel::test]
async fn own_pull_requests_name_the_agent_whose_name_points_at_them(app: Application) {
    let own = json!({
        "first": { "nodes": [own(307, "2026-12-08T10:00:00Z", Own::default())] },
        "second": { "nodes": [own(31, "2026-12-08T09:00:00Z", Own::default())] },
    });
    let _processes = process::fake()
        .with("gh api graphql *", move |process: &Invocation| {
            let is_own = process
                .arguments()
                .iter()
                .any(|argument| argument.to_string_lossy().starts_with("first=is:pr is:open archived:false author:@me"));
            let data = if is_own { own.clone() } else { no_reviews() };

            process::result().output(json!({ "data": data }).to_string())
        })
        .with(
            "solo processes list *",
            json!({ "ok": true, "data": { "processes": [
                { "id": 1, "name": "A: T-128/#307", "kind": "agent", "command": "claude 'Work on Trello card T-128'", "projectId": 42, "projectName": "sunny" },
            ] } })
            .to_string(),
        )
        .with(
            "solo agents list *",
            json!({ "ok": true, "data": { "agentTools": [{ "id": 3, "name": "Claude", "command": "claude", "enabled": true }] } })
                .to_string(),
        )
        .prevent_stray_processes();

    app.get("/pull-requests")
        .await
        .assert_inertia()
        .equals("ownPullRequests.0.number", 307)
        .equals("ownPullRequests.0.agent", "Claude")
        .equals("ownPullRequests.0.isPersonal", true)
        .equals("ownPullRequests.1.number", 31)
        .equals("ownPullRequests.1.agent", Value::Null);
}

#[laravel::test]
async fn a_pull_request_shows_its_changes_line_by_line_with_its_threads(app: Application) {
    create!(ReviewThread::factory() { repository: "techenby/ynava", number: 12_u64, body: "Why here?" })
        .await
        .unwrap();
    create!(ReviewThread::factory() { repository: "techenby/ynava", number: 13_u64 })
        .await
        .unwrap();
    create!(ViewedFile::factory() { number: 12_u64 }).await.unwrap();
    create!(ViewedFile::factory() { number: 13_u64, path: "README.md" })
        .await
        .unwrap();

    let _processes = process::fake()
        .with(
            "gh pr view 12 --repo techenby/ynava *",
            process::result().output(
                json!({
                    "number": 12,
                    "title": "Keep data in SQLite",
                    "url": "https://github.com/techenby/ynava/pull/12",
                    "author": { "login": "techenby" },
                    "isDraft": false,
                    "headRefOid": "abc123",
                    "headRefName": "sqlite",
                    "baseRefName": "main",
                    "additions": 2,
                    "deletions": 1,
                })
                .to_string(),
            ),
        )
        .with(
            "gh api repos/techenby/ynava/pulls/12/files *",
            process::result().output(
                json!([
                    [{
                        "filename": "src/app.rs",
                        "sha": "blob1",
                        "status": "modified",
                        "additions": 2,
                        "deletions": 1,
                        "patch": "@@ -10,3 +10,4 @@ fn configure() {\n     let app = App::new();\n-    app.postgres();\n+    app.sqlite();\n+    app.migrate();\n\\ No newline at end of file",
                    }],
                    [{ "filename": "public/icon.png", "status": "added", "additions": 0, "deletions": 0 }],
                ])
                .to_string(),
            ),
        )
        .prevent_stray_processes();

    app.get("/pull-requests/techenby/ynava/12")
        .await
        .assert_inertia()
        .component("PullRequests/Show")
        .equals("diff.pullRequest.title", "Keep data in SQLite")
        .equals("diff.pullRequest.head", "abc123")
        .equals("diff.pullRequest.isPersonal", true)
        .has_count("diff.files", 2)
        .equals("diff.files.0.hunks.0.header", "@@ -10,3 +10,4 @@ fn configure() {")
        .has_count("diff.files.0.hunks.0.lines", 4)
        .equals(
            "diff.files.0.hunks.0.lines.0",
            json!({ "kind": "context", "old": 10, "new": 10, "text": "    let app = App::new();" }),
        )
        .equals(
            "diff.files.0.hunks.0.lines.1",
            json!({ "kind": "removed", "old": 11, "new": null, "text": "    app.postgres();" }),
        )
        .equals(
            "diff.files.0.hunks.0.lines.3",
            json!({ "kind": "added", "old": null, "new": 12, "text": "    app.migrate();" }),
        )
        .has_count("diff.files.1.hunks", 0)
        .equals("diff.files.0.sha", "blob1")
        .has_count("threads", 1)
        .equals("threads.0.body", "Why here?")
        .has_count("viewedFiles", 1)
        .equals("viewedFiles.0.path", "src/app.rs");
}

#[laravel::test]
async fn a_pull_request_says_why_when_github_cant_load_it(app: Application) {
    let _processes = process::fake()
        .with(
            "gh *",
            process::result()
                .exit_code(1)
                .error_output("GraphQL: Could not resolve to a PullRequest"),
        )
        .prevent_stray_processes();

    app.get("/pull-requests/techenby/ynava/99")
        .await
        .assert_inertia()
        .equals("diff.error", "GitHub said: GraphQL: Could not resolve to a PullRequest")
        .has_count("threads", 0);
}

#[laravel::test]
async fn a_pull_request_shows_answers_and_which_threads_its_changes_have_outdated(app: Application) {
    let current = create!(ReviewThread::factory() { number: 12_u64, commit: "head" })
        .await
        .unwrap();
    let touched = create!(ReviewThread::factory() { number: 12_u64, commit: "old" })
        .await
        .unwrap();
    let untouched = create!(ReviewThread::factory() { number: 12_u64, commit: "old", path: "README.md" })
        .await
        .unwrap();
    let rewritten = create!(ReviewThread::factory() { number: 12_u64, commit: "gone" })
        .await
        .unwrap();
    create!(ReviewReply::factory() { review_thread: &current, body: "Because of the migrations.", commit: "abc1234" })
        .await
        .unwrap();

    let _processes = process::fake()
        .with(
            "gh pr view *",
            process::result().output(
                json!({
                    "number": 12, "title": "Keep data in SQLite", "url": "https://github.com/techenby/ynava/pull/12",
                    "author": { "login": "techenby" }, "isDraft": false, "headRefOid": "head",
                    "headRefName": "sqlite", "baseRefName": "main", "additions": 0, "deletions": 0,
                })
                .to_string(),
            ),
        )
        .with(
            "gh api repos/techenby/ynava/pulls/12/files *",
            process::result().output("[[]]"),
        )
        .with(
            "gh api repos/techenby/ynava/compare/old...head",
            process::result().output(json!({ "files": [{ "filename": "src/app.rs" }] }).to_string()),
        )
        .with(
            "gh api repos/techenby/ynava/compare/gone...head",
            process::result().exit_code(1).error_output("Not Found"),
        )
        .prevent_stray_processes();

    app.get("/pull-requests/techenby/ynava/12")
        .await
        .assert_inertia()
        .equals("threads.0.replies.0.body", "Because of the migrations.")
        .equals("threads.0.replies.0.commit", "abc1234")
        .missing("outdated")
        .load_deferred_groups(&["default"])
        .await
        .equals("outdated", json!([touched.id, rewritten.id]));

    let _ = untouched;
}

/// Fakes the `gh` CLI, answering the review queue's query and the own pull requests' query.
fn github(reviews: Value, own: Value) -> process::ProcessFake {
    process::fake()
        .with("gh api graphql *", move |process: &Invocation| {
            let is_own = process.arguments().iter().any(|argument| {
                argument
                    .to_string_lossy()
                    .starts_with("first=is:pr is:open archived:false author:@me")
            });
            let data = if is_own { own.clone() } else { reviews.clone() };

            process::result().output(json!({ "data": data }).to_string())
        })
        .prevent_stray_processes()
}

fn no_reviews() -> Value {
    json!({ "viewer": { "login": "techenby" }, "requested": { "nodes": [] }, "reviewed": { "nodes": [] } })
}

fn no_own_pull_requests() -> Value {
    json!({ "first": { "nodes": [] }, "second": { "nodes": [] } })
}

type Commit = (&'static str, &'static str, u32);

const OLD: Commit = ("old", "someone", 1);
const HEAD: Commit = ("head", "someone", 1);

fn review(number: u64, updated_at: &str, reviews: &[(&str, &str)], commits: &[Commit]) -> Value {
    json!({
        "number": number,
        "title": format!("Pull request {number}"),
        "url": format!("https://github.com/acme/app/pull/{number}"),
        "isDraft": false,
        "updatedAt": updated_at,
        "headRefOid": commits.last().unwrap().0,
        "author": { "login": "agent" },
        "repository": { "nameWithOwner": "acme/app" },
        "reviews": { "nodes": reviews.iter().map(|(login, oid)| json!({
            "author": { "login": login },
            "commit": { "oid": oid },
        })).collect::<Vec<_>>() },
        "commits": { "nodes": commits.iter().map(|(oid, author, parents)| json!({
            "commit": {
                "oid": oid,
                "parents": { "totalCount": parents },
                "author": { "user": { "login": author } },
            },
        })).collect::<Vec<_>>() },
    })
}

struct Own {
    draft: bool,
    merge_state: &'static str,
    review: Option<&'static str>,
    approvals: usize,
    checks: Option<&'static str>,
}

impl Default for Own {
    fn default() -> Self {
        Self {
            draft: false,
            merge_state: "CLEAN",
            review: None,
            approvals: 0,
            checks: None,
        }
    }
}

fn own(number: u64, updated_at: &str, state: Own) -> Value {
    json!({
        "number": number,
        "title": format!("Pull request {number}"),
        "url": format!("https://github.com/techenby/app/pull/{number}"),
        "isDraft": state.draft,
        "updatedAt": updated_at,
        "headRefName": format!("branch-{number}"),
        "mergeStateStatus": state.merge_state,
        "reviewDecision": state.review,
        "author": { "login": "agent" },
        "repository": { "nameWithOwner": "techenby/app" },
        "latestReviews": { "nodes": vec![json!({ "state": "APPROVED" }); state.approvals] },
        "head": { "nodes": [{ "commit": { "statusCheckRollup": state.checks.map(|state| json!({ "state": state })) } }] },
    })
}
