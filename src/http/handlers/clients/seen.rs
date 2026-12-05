use laravel::db::{self, col, values};
use laravel::prelude::*;

use crate::models::Client;

/// "Mark all seen": stop marking every change on the client's page.
pub async fn store(client: Client) -> laravel::Result<Redirect> {
    let now = laravel::now().timestamp();

    db::table("tasks")
        .filter(col("client_id").eq(client.id))
        .update(values! { seen_at: now })
        .await?;
    db::table("pull_requests")
        .filter(
            col("repo_id").is_in(
                db::table("repos")
                    .select(["id"])
                    .filter(col("client_id").eq(client.id)),
            ),
        )
        .update(values! { seen_at: now })
        .await?;

    Ok(Redirect::back())
}
