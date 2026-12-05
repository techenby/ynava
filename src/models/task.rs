use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Client, PullRequest};

/// Where a task's ticket lives...
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TaskSource {
    Jira,
    Trello,
}

/// Where a task stands, from its Jira or Trello status.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStage {
    InReview,
    InProgress,
    ToDo,
    Done,
}

impl TaskStage {
    /// The stages shown on a client's page, in order.
    pub const SHOWN: [Self; 3] = [Self::InReview, Self::InProgress, Self::ToDo];

    /// "In review" for Jira's "In Review", "Code Review", "QA" or "BA Review", and so on; any status
    /// it doesn't know is "To do"...
    #[must_use]
    /// The stage for a status name, like "BA Review", and Jira's category for it: "new",
    /// "indeterminate" or "done". The name decides where it's clear; the category catches the rest.
    pub fn from_status(status: Option<&str>, category: Option<&str>) -> Self {
        let status = status.unwrap_or_default().trim().to_lowercase();

        match status.as_str() {
            "done" | "closed" | "resolved" | "released" | "complete" | "completed" | "shipped" => {
                Self::Done
            }
            // "Ready for Deployment" or "Awaiting release": the work is done, only the release is left.
            _ if status.contains("deploy") || status.contains("release") => Self::Done,
            _ if status.contains("review") || status == "qa" || status.contains("testing") => {
                Self::InReview
            }
            "in progress" | "doing" | "in development" | "development" | "started" | "working" => {
                Self::InProgress
            }
            _ => match category {
                Some("done") => Self::Done,
                Some("indeterminate") => Self::InProgress,
                _ => Self::ToDo,
            },
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::InReview => "In review",
            Self::InProgress => "In progress",
            Self::ToDo => "To do",
            Self::Done => "Done",
        }
    }
}

#[model]
pub struct Task {
    pub id: i64,
    pub client_id: i64,
    #[default]
    pub source: TaskSource,
    pub ticket_key: String,
    pub title: String,
    pub status: Option<String>,
    /// Jira's category for the status, like "indeterminate" for "In Progress".
    pub status_category: Option<String>,
    pub assignee: Option<String>,
    pub assignee_avatar_url: Option<String>,
    /// A Trello card's number on its board, like 48 for "Trello #48".
    pub card_number: Option<i64>,
    /// The Trello board a card is on.
    pub trello_board: Option<String>,
    /// When a sync last saw it change, and how, like "Moved from In progress".
    pub changed_at: Option<Timestamp>,
    pub change_note: Option<String>,
    /// When the person last rested on its row: it stays marked while it changed after this.
    pub seen_at: Option<Timestamp>,
    pub url: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub client: BelongsTo<Client>,
    #[has_many]
    pub pull_requests: HasMany<PullRequest>,
}

impl Task {
    /// Whether a sync changed it since the person last looked.
    #[must_use]
    pub fn is_unseen(&self) -> bool {
        self.changed_at
            .is_some_and(|changed_at| self.seen_at.is_none_or(|seen_at| changed_at > seen_at))
    }

    #[must_use]
    pub fn stage(&self) -> TaskStage {
        TaskStage::from_status(self.status.as_deref(), self.status_category.as_deref())
    }

    /// "AH-214" for a Jira ticket, "Trello #48" for a Trello card.
    #[must_use]
    pub fn label(&self) -> String {
        match (self.source, self.card_number) {
            (TaskSource::Jira, _) => self.ticket_key.clone(),
            (TaskSource::Trello, Some(number)) => format!("Trello #{number}"),
            (TaskSource::Trello, None) => "Trello".to_owned(),
        }
    }
}

#[factory(Task)]
pub struct TaskFactory;

impl TaskFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Task> {
        create!(Task {
            client: Client::factory(),
            ticket_key: format!("ABC-{}", fake.unique().number(1..=999_999)),
            title: fake.sentence(),
            status: "To Do",
        })
    }
}
