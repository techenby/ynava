use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("review_replies", |table| {
            table.string("author").default("agent");
            table.timestamp("sent_at").nullable();
        })
        .await
}
