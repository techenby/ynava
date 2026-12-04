use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel_rust_tauri::Tauri;

use crate::http::handlers::clients;
use crate::models::{Client, Task};
use crate::services::desktop;
use crate::services::tickets::{self, TicketRef};

#[laravel::input]
#[validate(anyone, form = "task")]
pub struct NewTask {
    #[validate(required, max_length(500))]
    ticket: String,
}

pub async fn store(client: Client, Valid(input): Valid<NewTask>) -> laravel::Result<Redirect> {
    let Some(ticket) = TicketRef::parse(&input.ticket) else {
        invalid!(ticket => "Enter a Jira ticket like ABC-123, or paste a Trello card link.");
    };

    let already_added = Task::query()
        .filter(Task::ticket_key.eq(ticket.key()))
        .exists()
        .await?;
    if already_added {
        invalid!(ticket => format!("{} is already added.", ticket.key()));
    }

    let ticket = match tickets::find(&ticket).await? {
        Ok(ticket) => ticket,
        Err(message) => invalid!(ticket => message),
    };

    create!(client.tasks() {
        source: ticket.source,
        ticket_key: ticket.key,
        title: ticket.title,
        status: ticket.status,
        assignee: ticket.assignee,
        assignee_avatar_url: ticket.assignee_avatar_url,
        card_number: ticket.card_number,
        url: ticket.url,
    })
    .await?;

    Ok(redirect!(clients::show, &client))
}

pub async fn destroy(task: Task, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let client_id = task.client_id;

    let message = format!(
        "Remove “{}”? Its pull requests will move to “No ticket”.",
        task.title
    );
    if desktop::confirm(&tauri, "Remove task", &message).await? {
        task.delete().await?;
    }

    Ok(redirect!(clients::show, client_id))
}
