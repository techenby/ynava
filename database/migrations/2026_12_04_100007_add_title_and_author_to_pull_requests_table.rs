use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("pull_requests", |table| {
            table.string("title").nullable();
            table.string("author").nullable();
        })
        .await?;

    Ok(())
}
