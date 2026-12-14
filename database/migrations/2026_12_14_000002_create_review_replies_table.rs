use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("review_replies", |table| {
            table.id();
            table.foreign_id("review_thread_id").constrained().cascade_on_delete();
            table.text("body");
            table.string("commit").nullable();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("review_threads", |table| {
            table.timestamp("resolved_at").nullable();
        })
        .await
}
