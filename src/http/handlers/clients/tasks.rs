use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel_rust_tauri::Tauri;

use crate::http::handlers::clients;
use crate::models::{Client, Task};
use crate::services::{desktop, jira};

#[laravel::input]
#[validate(anyone, form = "task")]
pub struct NewTask {
    #[transform(uppercase)]
    #[validate(
        required,
        regex(r"\A[A-Z][A-Z0-9]*-[0-9]+\z"),
        unique(Task::ticket_key),
        label = "ticket"
    )]
    ticket_key: String,
}

pub async fn store(client: Client, Valid(input): Valid<NewTask>) -> laravel::Result<Redirect> {
    let ticket = match jira::find(&input.ticket_key).await {
        Ok(ticket) => ticket,
        Err(message) => invalid!(ticket_key => message),
    };

    create!(client.tasks() {
        ticket_key: ticket.key,
        title: ticket.title,
        status: ticket.status,
        assignee: ticket.assignee,
        url: ticket.url,
    })
    .await?;

    Ok(redirect!(clients::show, &client))
}

pub async fn destroy(task: Task, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let client_id = task.client_id;

    let message = format!(
        "Remove {}? Its pull requests will move to “No ticket”.",
        task.ticket_key
    );
    if desktop::confirm(&tauri, "Remove task", &message).await? {
        task.delete().await?;
    }

    Ok(redirect!(clients::show, client_id))
}
