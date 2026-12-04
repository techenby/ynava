use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::clients;
use crate::models::Task;
use crate::services::jira;

pub async fn store(mut task: Task, session: Session) -> laravel::Result<Redirect> {
    match jira::find(&task.ticket_key).await {
        Ok(ticket) => {
            update!(task {
                title: ticket.title,
                status: ticket.status,
                assignee: ticket.assignee,
                url: ticket.url,
            })
            .await?;
            session.flash("status", format!("Updated {} from Jira.", task.ticket_key));
        }
        Err(message) => session.flash("error", message),
    }

    Ok(redirect!(clients::show, task.client_id))
}
