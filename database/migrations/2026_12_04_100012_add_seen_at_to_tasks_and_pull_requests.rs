use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // When the person last looked at a change: a row stays marked while it changed after this.
    for table_name in ["tasks", "pull_requests"] {
        tx.schema()
            .alter(table_name, |table| {
                table.timestamp("seen_at").nullable();
            })
            .await?;

    }

    // Changes from before this count as seen, so they don't all light up at once.
    tx.query("UPDATE tasks SET seen_at = changed_at")
        .statement()
        .await?;
    tx.query("UPDATE pull_requests SET seen_at = changed_at")
        .statement()
        .await?;

    Ok(())
}
