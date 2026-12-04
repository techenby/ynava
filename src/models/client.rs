use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Repo, Task};

#[model]
pub struct Client {
    pub id: i64,
    pub name: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub repos: HasMany<Repo>,
    #[has_many]
    pub tasks: HasMany<Task>,
}

#[factory(Client)]
pub struct ClientFactory;

impl ClientFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Client> {
        create!(Client {
            name: fake.unique().company()
        })
    }
}
