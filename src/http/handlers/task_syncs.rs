use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::clients;
use crate::models::Task;
use crate::services::tickets::{self, TicketRef};

pub async fn store(mut task: Task, session: Session) -> laravel::Result<Redirect> {
    match tickets::find(&TicketRef::of(&task)).await? {
        Ok(ticket) => {
            update!(task {
                title: ticket.title,
                status: ticket.status,
                assignee: ticket.assignee,
                url: ticket.url,
            })
            .await?;
            session.flash("status", format!("Updated “{}”.", task.title));
        }
        Err(message) => session.flash("error", message),
    }

    Ok(redirect!(clients::show, task.client_id))
}
