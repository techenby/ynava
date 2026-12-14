use app::models::{ReviewReply, ReviewThread, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_agent_answers_a_thread(app: Application) {
    let thread = create!(ReviewThread::factory() { status: Status::Sent, sent_to: "A: #12" })
        .await
        .unwrap();

    app.post(format!("/api/review-threads/{}/replies", thread.id))
        .json(json!({ "body": "It runs first so the server can start.", "commit": "abc1234" }))
        .await
        .assert_created();

    app.assert_database_has(
        "review_replies",
        json!({ "review_thread_id": thread.id, "body": "It runs first so the server can start.", "commit": "abc1234" }),
    )
    .await;
    app.assert_database_has("review_threads", json!({ "id": thread.id, "status": "answered" }))
        .await;
}

#[laravel::test]
async fn a_new_answer_reopens_a_resolved_thread(app: Application) {
    let thread = create!(ReviewThread::factory() { status: Status::Answered, resolved_at: laravel::now() })
        .await
        .unwrap();

    app.post(format!("/api/review-threads/{}/replies", thread.id))
        .json(json!({ "body": "One more thing." }))
        .await
        .assert_created();

    app.assert_database_has("review_threads", json!({ "id": thread.id, "resolved_at": null }))
        .await;
    app.assert_database_has(
        "review_replies",
        json!({ "review_thread_id": thread.id, "commit": null }),
    )
    .await;
}

#[laravel::test]
async fn an_answer_needs_a_body_and_a_thread(app: Application) {
    let thread = ReviewThread::factory().create().await.unwrap();

    app.post(format!("/api/review-threads/{}/replies", thread.id))
        .json(json!({ "body": "" }))
        .await
        .assert_status(422);
    app.post("/api/review-threads/999/replies")
        .json(json!({ "body": "Hello" }))
        .await
        .assert_not_found();

    app.assert_database_empty("review_replies").await;
}

#[laravel::test]
async fn a_thread_can_be_resolved_and_reopened(app: Application) {
    let thread = create!(ReviewThread::factory() { status: Status::Answered })
        .await
        .unwrap();
    ReviewReply::factory()
        .for_(ReviewReply::review_thread, &thread)
        .create()
        .await
        .unwrap();

    app.post(format!("/review-threads/{}/resolution", thread.id))
        .from("/pull-requests/techenby/ynava/1")
        .await
        .assert_redirect_back();
    app.assert_database_missing("review_threads", json!({ "id": thread.id, "resolved_at": null }))
        .await;

    app.delete(format!("/review-threads/{}/resolution", thread.id))
        .from("/pull-requests/techenby/ynava/1")
        .await
        .assert_redirect_back();
    app.assert_database_has("review_threads", json!({ "id": thread.id, "resolved_at": null }))
        .await;
}
