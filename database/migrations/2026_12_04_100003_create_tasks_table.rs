use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.foreign_id("client_id").constrained().cascade_on_delete();
            table.string("ticket_key").unique();
            table.string("title");
            table.string("status").nullable();
            table.string("assignee").nullable();
            table.string("url").nullable();
            table.timestamps();
        })
        .await?;

    Ok(())
}
