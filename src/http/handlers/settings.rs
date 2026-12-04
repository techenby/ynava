use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::TrelloAccount;

#[laravel::input]
#[validate(anyone, form = "trello")]
pub struct TrelloCredentials {
    #[validate(required, max_length(255), label = "API key")]
    api_key: String,
    #[validate(required, max_length(1000))]
    token: String,
}

pub async fn show() -> laravel::Result<Page> {
    let is_trello_connected = TrelloAccount::query().exists().await?;

    Ok(inertia::render(
        "Settings/Show",
        props! { is_trello_connected },
    ))
}

pub async fn update(
    session: Session,
    Valid(input): Valid<TrelloCredentials>,
) -> laravel::Result<Redirect> {
    match TrelloAccount::query().first().await? {
        Some(mut account) => {
            update!(account {
                api_key: &input.api_key,
                token: &input.token
            })
            .await?;
        }
        None => {
            create!(TrelloAccount {
                api_key: &input.api_key,
                token: &input.token
            })
            .await?;
        }
    }

    session.flash("status", "Saved your Trello key and token.");
    Ok(redirect!(show))
}
