use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("tasks", |table| {
            table.id();
            table.string("title");
            table.boolean("done").default(false);
            table.timestamps();
        })
        .await?;

    for title in [
        "Try checking off a task (you'll get a native notification)",
        "Try deleting a task (you'll get a native confirm dialog)",
        "Hover over the menu bar icon to see the open task count",
    ] {
        tx.query("INSERT INTO tasks (title, done) VALUES (?, ?)")
            .bind(title)
            .bind(false)
            .insert()
            .await?;
    }

    Ok(())
}
