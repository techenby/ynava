use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Client, Task, TaskSource, TaskStage};
use crate::services::tickets::{self, TicketRef};
use crate::support::mentions;

#[laravel::query]
pub struct PreviewQuery {
    #[serde(default)]
    ticket: Option<String>,
}

/// What adding a ticket would do, shown as it's typed: the ticket, the stage it lands in, and the
/// open pull requests that link to it by themselves.
#[derive(Serialize)]
pub struct Preview {
    /// "found", "invalid", "added" or "not_found".
    state: &'static str,
    message: Option<String>,
    ticket: Option<TicketPreview>,
    will_link: Vec<WillLink>,
}

#[derive(Serialize)]
struct TicketPreview {
    label: String,
    title: String,
    status: Option<String>,
    source: TaskSource,
    stage: TaskStage,
    stage_label: &'static str,
}

#[derive(Serialize)]
struct WillLink {
    id: i64,
    repo_name: String,
    number: i64,
    title: String,
    url: String,
    is_draft: bool,
    reason: String,
}

pub async fn show(
    client: Client,
    Query(query): Query<PreviewQuery>,
) -> laravel::Result<Json<Preview>> {
    let input = query.ticket.unwrap_or_default();
    let Some(ticket) = TicketRef::parse(&input) else {
        return Ok(Json(Preview::not_found(
            "invalid",
            "Enter a Jira key like ABC-123, or paste a Trello card link.",
        )));
    };

    if Task::query()
        .filter(Task::ticket_key.eq(ticket.key()))
        .exists()
        .await?
    {
        return Ok(Json(Preview::not_found(
            "added",
            &format!("{} is already added.", ticket.key()),
        )));
    }

    let found = match tickets::find(&ticket).await? {
        Ok(found) => found,
        Err(message) => return Ok(Json(Preview::not_found("not_found", &message))),
    };

    let will_link = mentions::untracked_mentioning(&client, &ticket)
        .await?
        .into_iter()
        .map(|mention| WillLink {
            id: mention.pull_request.id,
            repo_name: mention
                .repo
                .full_name
                .rsplit('/')
                .next()
                .unwrap_or(&mention.repo.full_name)
                .to_owned(),
            number: mention.pull_request.number,
            title: mention.pull_request.title.clone().unwrap_or_default(),
            url: format!(
                "https://github.com/{}/pull/{}",
                mention.repo.full_name, mention.pull_request.number
            ),
            is_draft: mention.pull_request.is_draft,
            reason: mention.reason,
        })
        .collect();
    let stage = TaskStage::from_status(found.status.as_deref(), found.status_category.as_deref());
    let label = match (found.source, found.card_number) {
        (TaskSource::Trello, Some(number)) => format!("Trello #{number}"),
        (TaskSource::Trello, None) => "Trello".to_owned(),
        (TaskSource::Jira, _) => found.key.clone(),
    };

    Ok(Json(Preview {
        state: "found",
        message: None,
        ticket: Some(TicketPreview {
            label,
            title: found.title,
            status: found.status,
            source: found.source,
            stage,
            stage_label: stage.label(),
        }),
        will_link,
    }))
}

impl Preview {
    fn not_found(state: &'static str, message: &str) -> Self {
        Self {
            state,
            message: Some(message.to_owned()),
            ticket: None,
            will_link: Vec::new(),
        }
    }
}
