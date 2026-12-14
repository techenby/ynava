use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_threads", |table| {
            table.string("sent_to").nullable();
            table.timestamp("sent_at").nullable();
        })
        .await
}
