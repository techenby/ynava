use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("trello_accounts", |table| {
            table.id();
            table.text("api_key");
            table.text("token");
            table.timestamps();
        })
        .await?;

    Ok(())
}
