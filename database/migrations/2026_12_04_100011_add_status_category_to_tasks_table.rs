use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tasks", |table| {
            // Jira's category for the status: "new", "indeterminate" or "done". Null for Trello cards,
            // and for Jira tasks until their next sync.
            table.string("status_category").nullable();
        })
        .await?;

    Ok(())
}
