use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Repo, Task};

#[model]
pub struct PullRequest {
    pub id: i64,
    pub repo_id: i64,
    pub task_id: Option<i64>,
    pub number: i64,
    pub title: Option<String>,
    /// The GitHub login of whoever opened it.
    pub author: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub repo: BelongsTo<Repo>,
    #[belongs_to]
    pub task: BelongsTo<Option<Task>>,
}

#[factory(PullRequest)]
pub struct PullRequestFactory;

impl PullRequestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PullRequest> {
        create!(PullRequest {
            repo: Repo::factory(),
            number: fake.unique().number(1..=999_999),
        })
    }
}
