use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("repos", |table| {
            table.id();
            table.foreign_id("client_id").constrained().cascade_on_delete();
            // The GitHub "owner/name", e.g. "acme/monorepo".
            table.string("full_name").unique();
            table.timestamps();
        })
        .await?;

    Ok(())
}
