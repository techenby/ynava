use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Repo, Task};

#[model]
pub struct Client {
    pub id: i64,
    pub name: String,
    pub synced_at: Option<Timestamp>,
    pub sync_started_at: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[has_many]
    pub repos: HasMany<Repo>,
    #[has_many]
    pub tasks: HasMany<Task>,
}

impl Client {
    /// How often a client's PRs and tickets are pulled again.
    pub const SYNC_EVERY: i64 = 5;

    /// A sync started in the last two minutes is still running; an older one died...
    #[must_use]
    pub fn is_syncing(&self) -> bool {
        self.sync_started_at
            .is_some_and(|started| !started.plus(2.minutes()).is_past())
    }

    /// Whether the client's PRs and tickets are due to be pulled again.
    #[must_use]
    pub fn needs_sync(&self) -> bool {
        !self.is_syncing()
            && self
                .synced_at
                .is_none_or(|synced| synced.plus(Self::SYNC_EVERY.minutes()).is_past())
    }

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
            name: fake.unique().company(),
            synced_at: laravel::now(),
        })
    }
}
