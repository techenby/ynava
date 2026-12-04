use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Client, PullRequest};

#[model]
pub struct Repo {
    pub id: i64,
    pub client_id: i64,
    pub full_name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub client: BelongsTo<Client>,
    #[has_many]
    pub pull_requests: HasMany<PullRequest>,
}

#[factory(Repo)]
pub struct RepoFactory;

impl RepoFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Repo> {
        create!(Repo {
            client: Client::factory(),
            full_name: format!("{}/{}", fake.word(), fake.unique().slug()),
        })
    }
}
