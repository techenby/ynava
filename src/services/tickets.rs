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
    /// Jira's category for the status: "new", "indeterminate" or "done". None for Trello.
    pub status_category: Option<String>,
    pub assignee: Option<String>,
    pub assignee_avatar_url: Option<String>,
    pub url: Option<String>,
    /// A Trello card's number on its board, and the board's name.
    pub card_number: Option<i64>,
    pub board: Option<String>,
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

    /// Every ticket mentioned in some text, in order: Trello card links, and Jira keys written in
    /// capitals (`ABC-123`), so words like "pre-1" don't count.
    #[must_use]
    pub fn find_in(text: &str) -> Vec<Self> {
        let mut found: Vec<Self> = Vec::new();

        for word in text.split(|c: char| c.is_whitespace() || "()[]{}<>\"'`,;:!".contains(c)) {
            let ticket = if word.contains("trello.com/c/") {
                Self::parse(word)
            } else {
                leading_jira_key(word).map(Self::Jira)
            };

            if let Some(ticket) = ticket
                && !found.contains(&ticket)
            {
                found.push(ticket);
            }
        }

        found
    }

    /// The ticket a pull request's branch starts with, like `abc-123-badge-download`.
    #[must_use]
    pub fn in_branch(branch: &str) -> Option<Self> {
        let name = branch.rsplit('/').next().unwrap_or(branch);

        leading_jira_key(&name.to_uppercase()).map(Self::Jira)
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

/// `ABC-123` from the start of `ABC-123`, `ABC-123.` or `ABC-123-BADGE-DOWNLOAD`; Jira project keys
/// are at least two characters...
fn leading_jira_key(word: &str) -> Option<String> {
    let (project, rest) = word.split_once('-')?;
    let number: String = rest.chars().take_while(char::is_ascii_digit).collect();

    let is_project = project.len() >= 2
        && project.starts_with(|c: char| c.is_ascii_uppercase())
        && project
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    let ends_cleanly = rest[number.len()..]
        .chars()
        .next()
        .is_none_or(|c| !c.is_ascii_alphanumeric());

    (is_project && !number.is_empty() && ends_cleanly).then(|| format!("{project}-{number}"))
}

/// Fetch the ticket from wherever it lives. The error is a message to show the user.
pub async fn find(ticket: &TicketRef) -> laravel::Result<Result<Ticket, String>> {
    match ticket {
        TicketRef::Jira(key) => Ok(jira::find(key).await),
        TicketRef::Trello(short_link) => trello::find(short_link).await,
    }
}
