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

#[model]
pub struct Task {
    pub id: i64,
    pub client_id: i64,
    #[default]
    pub source: TaskSource,
    pub ticket_key: String,
    pub title: String,
    pub status: Option<String>,
    pub assignee: Option<String>,
    pub url: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub client: BelongsTo<Client>,
    #[has_many]
    pub pull_requests: HasMany<PullRequest>,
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
