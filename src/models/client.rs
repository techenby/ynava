use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::{Repo, Task};

#[model]
pub struct Client {
    pub id: i64,
    pub name: String,
    /// Initials chosen in Client settings, in place of ones made from the name.
    pub initials: Option<String>,
    pub synced_at: Option<Timestamp>,
    pub sync_started_at: Option<Timestamp>,
    /// When the latest sync began: rows it changed are marked on the client page.
    pub last_sync_started_at: Option<Timestamp>,
    pub syncing_source: Option<String>,
    pub github_synced_at: Option<Timestamp>,
    pub github_error: Option<String>,
    pub jira_synced_at: Option<Timestamp>,
    pub jira_error: Option<String>,
    pub trello_synced_at: Option<Timestamp>,
    pub trello_error: Option<String>,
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

    /// The letters on the client's rail tile: the ones chosen in Client settings, or made from the
    /// name, like "AH" for "Acme Health" and "TE" for "TechEnby".
    #[must_use]
    pub fn rail_initials(&self) -> String {
        if let Some(initials) = self
            .initials
            .as_deref()
            .filter(|initials| !initials.trim().is_empty())
        {
            return initials.trim().to_uppercase();
        }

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
