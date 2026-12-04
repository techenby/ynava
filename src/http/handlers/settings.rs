use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::view::View;

use crate::models::TrelloAccount;

#[laravel::input]
#[validate(anyone, form = "trello")]
pub struct TrelloCredentials {
    #[validate(required, max_length(255), label = "API key")]
    api_key: String,
    #[validate(required, max_length(1000))]
    token: String,
}

pub async fn show() -> laravel::Result<View> {
    let is_trello_connected = TrelloAccount::query().exists().await?;

    Ok(view("ynava::settings.show", data! { is_trello_connected }))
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
