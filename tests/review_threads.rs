use app::models::ReviewThread;
use laravel::model::create;
use laravel::testing::prelude::*;

const PULL_REQUEST: &str = "/pull-requests/techenby/ynava/12";

#[laravel::test]
async fn a_line_gets_a_draft_thread(app: Application) {
    app.post(format!("{PULL_REQUEST}/threads"))
        .from(PULL_REQUEST)
        .json(json!({
            "path": "src/app.rs",
            "line": 14,
            "side": "right",
            "commit": "abc123",
            "kind": "question",
            "body": "Why does this run before the migrations?",
        }))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "review_threads",
        json!({
            "repository": "techenby/ynava",
            "number": 12,
            "path": "src/app.rs",
            "line": 14,
            "side": "right",
            "commit": "abc123",
            "kind": "question",
            "body": "Why does this run before the migrations?",
            "status": "draft",
        }),
    )
    .await;
}

#[laravel::test]
async fn a_thread_needs_something_to_say(app: Application) {
    app.post(format!("{PULL_REQUEST}/threads"))
        .from(PULL_REQUEST)
        .json(json!({
            "path": "src/app.rs",
            "line": 14,
            "side": "right",
            "commit": "abc123",
            "kind": "comment",
            "body": "",
        }))
        .await
        .assert_status(422);

    app.assert_database_empty("review_threads").await;
}

#[laravel::test]
async fn a_thread_can_cover_a_range_of_lines(app: Application) {
    app.post(format!("{PULL_REQUEST}/threads"))
        .from(PULL_REQUEST)
        .json(json!({
            "path": "src/app.rs",
            "start_line": 12,
            "line": 18,
            "side": "right",
            "commit": "abc123",
            "kind": "suggestion",
            "body": "Pull this into its own function.",
        }))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has("review_threads", json!({ "start_line": 12, "line": 18 }))
        .await;
}

#[laravel::test]
async fn a_range_has_to_start_before_its_last_line(app: Application) {
    app.post(format!("{PULL_REQUEST}/threads"))
        .from(PULL_REQUEST)
        .json(json!({
            "path": "src/app.rs",
            "start_line": 18,
            "line": 18,
            "side": "right",
            "commit": "abc123",
            "kind": "comment",
            "body": "Hello",
        }))
        .await
        .assert_status(422);

    app.assert_database_empty("review_threads").await;
}

#[laravel::test]
async fn a_repo_name_has_to_be_a_github_name(app: Application) {
    app.post("/pull-requests/techenby/..%2Fusers/12/threads")
        .json(json!({
            "path": "src/app.rs",
            "line": 14,
            "side": "right",
            "commit": "abc123",
            "kind": "comment",
            "body": "Hello",
        }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn a_draft_can_be_reworded_and_changed_to_another_kind(app: Application) {
    let thread = create!(ReviewThread::factory() { body: "Rename this" }).await.unwrap();

    app.patch(format!("/review-threads/{}", thread.id))
        .from(PULL_REQUEST)
        .json(json!({ "kind": "suggestion", "body": "Call it `server`" }))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "review_threads",
        json!({ "id": thread.id, "kind": "suggestion", "body": "Call it `server`", "line": 1 }),
    )
    .await;
}

#[laravel::test]
async fn a_draft_can_be_deleted(app: Application) {
    let thread = ReviewThread::factory().create().await.unwrap();

    app.delete(format!("/review-threads/{}", thread.id))
        .from(PULL_REQUEST)
        .await
        .assert_redirect_back();

    app.assert_model_missing(&thread).await;
}
