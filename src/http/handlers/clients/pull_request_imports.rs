use laravel::prelude::*;

use crate::actions::{ImportSummary, import_pull_requests};
use crate::http::handlers::clients;
use crate::models::Client;

pub async fn store(client: Client, session: Session) -> laravel::Result<Redirect> {
    let summary = import_pull_requests(&client).await?;

    session.flash("status", describe(&summary));
    if !summary.problems.is_empty() {
        session.flash("error", summary.problems.join(" "));
    }

    Ok(redirect!(clients::show, &client))
}

fn describe(summary: &ImportSummary) -> String {
    let mut message = format!(
        "Found {} open pull request{}: {} new",
        summary.found,
        if summary.found == 1 { "" } else { "s" },
        summary.added,
    );
    if summary.linked > 0 {
        message.push_str(&format!(", {} linked to a ticket", summary.linked));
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
