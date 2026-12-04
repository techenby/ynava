use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("pull_requests", |table| {
            // Null until a sync has asked GitHub how a closed pull request ended...
            table.boolean("is_merged").nullable();
        })
        .await?;

    Ok(())
}
