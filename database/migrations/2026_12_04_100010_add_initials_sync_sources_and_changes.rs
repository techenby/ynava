use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("clients", |table| {
            table.string("initials").nullable();
            table.timestamp("last_sync_started_at").nullable();
            // Which source the running sync is on: "github", "jira" or "trello"...
            table.string("syncing_source").nullable();
            table.timestamp("github_synced_at").nullable();
            table.text("github_error").nullable();
            table.timestamp("jira_synced_at").nullable();
            table.text("jira_error").nullable();
            table.timestamp("trello_synced_at").nullable();
            table.text("trello_error").nullable();
        })
        .await?;

    tx.schema()
        .alter("tasks", |table| {
            table.string("trello_board").nullable();
            table.timestamp("changed_at").nullable();
            table.string("change_note").nullable();
        })
        .await?;

    tx.schema()
        .alter("pull_requests", |table| {
            table.string("branch").nullable();
            table.timestamp("changed_at").nullable();
            table.string("change_note").nullable();
        })
        .await?;

    Ok(())
}
