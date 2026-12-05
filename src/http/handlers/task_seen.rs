use laravel::db::{self, col, values};
use laravel::prelude::*;

use crate::models::Task;

/// The person has looked at a task's changes (by resting on its row): stop marking it and its
/// pull requests. Leaves `updated_at` alone, which says when the task was last refreshed.
pub async fn store(task: Task) -> laravel::Result<Redirect> {
    let now = laravel::now().timestamp();

    db::table("tasks")
        .filter(col("id").eq(task.id))
        .update(values! { seen_at: now })
        .await?;
    db::table("pull_requests")
        .filter(col("task_id").eq(task.id))
        .update(values! { seen_at: now })
        .await?;

    Ok(Redirect::back())
}
