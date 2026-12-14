use app::models::{Author, ReviewReply, ReviewThread, Status};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_follow_up_waits_on_its_thread_to_be_sent(app: Application) {
    let thread = create!(ReviewThread::factory() { status: Status::Answered, sent_to: "A: #1" })
        .await
        .unwrap();

    app.post(format!("/review-threads/{}/follow-ups", thread.id))
        .from("/pull-requests/techenby/ynava/1")
        .json(json!({ "body": "Could it be a constant?" }))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "review_replies",
        json!({ "review_thread_id": thread.id, "author": "me", "body": "Could it be a constant?", "sent_at": null }),
    )
    .await;
}

#[laravel::test]
async fn an_unsent_follow_up_can_be_deleted_but_nothing_already_said(app: Application) {
    let thread = create!(ReviewThread::factory() { status: Status::Answered })
        .await
        .unwrap();
    let unsent = create!(ReviewReply::factory() { review_thread: &thread, author: Author::Me })
        .await
        .unwrap();
    let sent = create!(ReviewReply::factory() { review_thread: &thread, author: Author::Me, sent_at: laravel::now() })
        .await
        .unwrap();
    let answer = create!(ReviewReply::factory() { review_thread: &thread })
        .await
        .unwrap();

    app.delete(format!("/follow-ups/{}", unsent.id))
        .from("/pull-requests/techenby/ynava/1")
        .await
        .assert_redirect_back();
    app.delete(format!("/follow-ups/{}", sent.id)).await.assert_not_found();
    app.delete(format!("/follow-ups/{}", answer.id))
        .await
        .assert_not_found();

    app.assert_model_missing(&unsent).await;
    app.assert_model_exists(&sent).await;
    app.assert_model_exists(&answer).await;
}
