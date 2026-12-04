use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("clients", |table| {
            table.timestamp("synced_at").nullable();
            table.timestamp("sync_started_at").nullable();
        })
        .await?;

    tx.schema()
        .alter("tasks", |table| {
            table.integer("card_number").nullable();
            table.string("assignee_avatar_url").nullable();
        })
        .await?;

    tx.schema()
        .alter("pull_requests", |table| {
            table.boolean("is_open").default(true);
            table.boolean("is_draft").default(false);
            table.string("checks").nullable();
            table.integer("approvals").default(0);
            table.boolean("changes_requested").default(false);
            table.boolean("review_requested").default(false);
        })
        .await?;

    Ok(())
}
