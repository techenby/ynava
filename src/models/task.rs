use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Client, PullRequest};

#[model]
pub struct Task {
    pub id: i64,
    pub client_id: i64,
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
