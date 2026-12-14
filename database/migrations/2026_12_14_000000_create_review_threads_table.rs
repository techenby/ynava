use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("review_threads", |table| {
            table.id();
            table.string("repository");
            table.big_integer("number");
            table.string("path").length(1000);
            table.integer("line");
            table.string("side");
            table.string("commit");
            table.string("kind");
            table.text("body");
            table.string("status");
            table.timestamps();

            table.index(["repository", "number"]);
        })
        .await
}
