use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("pull_requests", |table| {
            table.id();
            table.foreign_id("repo_id").constrained().cascade_on_delete();
            // Null for DX pull requests that have no ticket.
            table.foreign_id("task_id").nullable().constrained().null_on_delete();
            table.integer("number");
            table.timestamps();
            table.unique(["repo_id", "number"]);
        })
        .await?;

    Ok(())
}
