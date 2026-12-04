use laravel::crypt::Encrypted;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

/// The Trello API key and token entered on the Settings page; there's at most one...
#[model]
pub struct TrelloAccount {
    pub id: i64,
    #[serde(skip)]
    pub api_key: Encrypted<String>,
    #[serde(skip)]
    pub token: Encrypted<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

#[factory(TrelloAccount)]
pub struct TrelloAccountFactory;

impl TrelloAccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TrelloAccount> {
        create!(TrelloAccount {
            api_key: fake.alphanumeric(32),
            token: fake.alphanumeric(64),
        })
    }
}
