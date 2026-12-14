use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("viewed_files", |table| {
            table.id();
            table.string("repository");
            table.big_integer("number");
            table.string("path").length(1000);
            table.string("sha");
            table.timestamps();

            table.unique(["repository", "number", "path"]);
        })
        .await
}
