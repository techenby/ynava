use laravel::prelude::*;

use crate::actions::{SyncSummary, sync_client};
use crate::http::handlers::clients;
use crate::models::Client;

pub async fn store(client: Client, session: Session) -> laravel::Result<Redirect> {
    let client_id = client.id;
    let summary = sync_client(client).await?;

    session.flash("status", describe(&summary));
    if !summary.problems.is_empty() {
        session.flash("error", summary.problems.join(" "));
    }

    Ok(redirect!(clients::show, client_id))
}

fn describe(summary: &SyncSummary) -> String {
    let mut message = format!(
        "Synced {} open pull request{}: {} new",
        summary.found,
        if summary.found == 1 { "" } else { "s" },
        summary.added,
    );
    if summary.linked > 0 {
        message.push_str(&format!(", {} linked to a task", summary.linked));
    }
    if summary.tasks_created > 0 {
        message.push_str(&format!(
            ", {} new task{} from their tickets",
            summary.tasks_created,
            if summary.tasks_created == 1 { "" } else { "s" }
        ));
    }
    message.push('.');

    message
}
