use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_threads", |table| {
            table.integer("start_line").nullable();
        })
        .await
}
