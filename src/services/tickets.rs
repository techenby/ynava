use crate::models::{Task, TaskSource};
use crate::services::{jira, trello};

/// A ticket as fetched from Jira or Trello.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub source: TaskSource,
    /// The Jira key (`ABC-123`) or the Trello card's short link (`AbCd1234`).
    pub key: String,
    pub title: String,
    pub status: Option<String>,
    pub assignee: Option<String>,
    pub url: Option<String>,
}

/// Which ticket someone asked for: a Jira key like `ABC-123`, or a Trello card link.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TicketRef {
    Jira(String),
    Trello(String),
}

impl TicketRef {
    /// Read what was typed or pasted: `abc-123`, or `https://trello.com/c/AbCd1234/12-some-card`.
    #[must_use]
    pub fn parse(input: &str) -> Option<Self> {
        let input = input.trim();

        if let Some((_, rest)) = input.split_once("trello.com/c/") {
            let short_link = rest.split(['/', '?', '#']).next().unwrap_or_default();
            let is_short_link =
                !short_link.is_empty() && short_link.chars().all(|c| c.is_ascii_alphanumeric());
            return is_short_link.then(|| Self::Trello(short_link.to_owned()));
        }

        let key = input.to_uppercase();
        let (project, number) = key.split_once('-')?;
        let is_project = project.starts_with(|c: char| c.is_ascii_alphabetic())
            && project.chars().all(|c| c.is_ascii_alphanumeric());
        let is_number = !number.is_empty() && number.chars().all(|c| c.is_ascii_digit());

        (is_project && is_number).then_some(Self::Jira(key))
    }

    /// The key a task stores for this ticket.
    #[must_use]
    pub fn key(&self) -> &str {
        match self {
            Self::Jira(key) | Self::Trello(key) => key,
        }
    }

    /// The ticket a task was created from.
    #[must_use]
    pub fn of(task: &Task) -> Self {
        match task.source {
            TaskSource::Jira => Self::Jira(task.ticket_key.clone()),
            TaskSource::Trello => Self::Trello(task.ticket_key.clone()),
        }
    }
}

/// Fetch the ticket from wherever it lives. The error is a message to show the user.
pub async fn find(ticket: &TicketRef) -> laravel::Result<Result<Ticket, String>> {
    match ticket {
        TicketRef::Jira(key) => Ok(jira::find(key).await),
        TicketRef::Trello(short_link) => trello::find(short_link).await,
    }
}
