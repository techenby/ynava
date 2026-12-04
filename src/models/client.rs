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

impl Client {
    /// Two letters for the client rail: "AH" for "Acme Health", "TE" for "TechEnby".
    #[must_use]
    pub fn initials(&self) -> String {
        let words: Vec<&str> = self.name.split_whitespace().collect();
        let letters: String = match words.as_slice() {
            [first, second, ..] => first
                .chars()
                .take(1)
                .chain(second.chars().take(1))
                .collect(),
            [only] => only.chars().take(2).collect(),
            [] => String::new(),
        };

        letters.to_uppercase()
    }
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
