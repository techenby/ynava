use laravel::model::update;
use laravel::prelude::*;

use crate::models::Task;
use crate::services::tickets::{self, TicketRef};

pub async fn store(mut task: Task, session: Session) -> laravel::Result<Redirect> {
    match tickets::find(&TicketRef::of(&task)).await? {
        Ok(ticket) => {
            update!(task {
                title: ticket.title,
                status: ticket.status,
                status_category: ticket.status_category,
                assignee: ticket.assignee,
                assignee_avatar_url: ticket.assignee_avatar_url,
                card_number: ticket.card_number,
                url: ticket.url,
            })
            .await?;
            session.flash("status", format!("Updated “{}”.", task.title));
        }
        Err(message) => session.flash("error", message),
    }

    Ok(Redirect::back())
}
