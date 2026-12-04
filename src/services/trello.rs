use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;

use crate::models::{TaskSource, TrelloAccount};
use crate::services::tickets::Ticket;

/// Fetch a card by its short link with the key and token saved on the Settings page.
///
/// The inner error is a message to show the user.
pub async fn find(short_link: &str) -> laravel::Result<Result<Ticket, String>> {
    let Some(account) = TrelloAccount::query().first().await? else {
        return Ok(Err("Connect Trello in Settings first.".to_owned()));
    };

    let request = client::get("https://api.trello.com/1/cards/{card}")
        .url_parameters([("card", short_link)])
        .query(json!({
            "key": account.api_key.as_str(),
            "token": account.token.as_str(),
            "fields": "name,shortLink,shortUrl",
            "list": true,
            "members": true,
            "member_fields": "fullName",
        }))
        .timeout(15.seconds());

    let response = match request.await {
        Ok(response) => response,
        Err(client::Error::Connection(_)) => return Ok(Err("Couldn't reach Trello.".to_owned())),
        Err(error) => return Err(error.into()),
    };

    if response.status() == 401 {
        return Ok(Err(
            "Trello didn't accept your API key or token. Check them in Settings.".to_owned(),
        ));
    }
    if response.status() == 404 || response.status() == 400 {
        return Ok(Err("Trello couldn't find that card.".to_owned()));
    }

    let card: Card = response.ensure_successful()?.json()?;

    Ok(Ok(Ticket {
        source: TaskSource::Trello,
        key: card.short_link,
        title: card.name,
        status: card.list.map(|list| list.name),
        assignee: Some(
            card.members
                .into_iter()
                .map(|member| member.full_name)
                .collect::<Vec<_>>()
                .join(", "),
        )
        .filter(|names| !names.is_empty()),
        url: Some(card.short_url),
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Card {
    name: String,
    short_link: String,
    short_url: String,
    list: Option<List>,
    #[serde(default)]
    members: Vec<Member>,
}

#[derive(Deserialize)]
struct List {
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Member {
    full_name: String,
}
