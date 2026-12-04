use app::http::handlers::task_syncs;
use app::models::Task;
use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

#[laravel::test]
async fn refreshing_a_task_pulls_the_latest_from_jira(app: Application) -> laravel::Result<()> {
    let _processes = process::fake().with(
        "jira issue view ABC-123 --raw",
        include_str!("fixtures/jira-issue-view.json"),
    );
    let task =
        create!(Task::factory() { ticket_key: "ABC-123", title: "Old title", status: "To Do" })
            .await?;

    app.post(route!(task_syncs::store, &task)?)
        .await
        .assert_redirect();

    let task = Task::find_or_fail(task.id).await?;
    assert_eq!(task.title, "Events: attendees can download their badge");
    assert_eq!(task.status.as_deref(), Some("In Progress"));

    Ok(())
}
