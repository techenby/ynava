use laravel::http::client;
use laravel::prelude::*;
use laravel::stream::{self, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::services::Trello;
use crate::links::Links;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub name: String,
    pub short_link: String,
    pub url: String,
    pub cards: Vec<Card>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// How agents and branches name the card, such as "T-128" for card #128.
    pub key: String,
    pub number: u64,
    pub name: String,
    pub list: String,
    pub url: String,
    /// The Solo project this card's agents start in, when its board is mapped to one.
    pub agent_project: Option<String>,
    #[serde(flatten)]
    pub links: Links,
}

/// The open cards on each of the configured boards, in board order, or `None` when Trello isn't set up.
pub async fn boards() -> laravel::Result<Option<Vec<Board>>> {
    let trello = laravel::config().section::<Trello>().clone();
    let present = |value: Option<String>| value.filter(|value| !value.trim().is_empty());
    let (Some(key), Some(token)) = (present(trello.key), present(trello.token)) else {
        return Ok(None);
    };
    let board_ids = trello.boards.into_iter().filter(|board| !board.trim().is_empty());

    let responses: Vec<_> = stream::iter(board_ids)
        .map(|board: String| {
            client::get("https://api.trello.com/1/boards/{board}")
                .url_parameters([("board", board.trim())])
                .query(json!({
                    "key": key,
                    "token": token,
                    "fields": "name,url,shortLink",
                    "lists": "open",
                    "list_fields": "name",
                    "cards": "open",
                    "card_fields": "name,shortUrl,idShort,idList",
                }))
                .timeout(15.seconds())
                .send()
        })
        .buffered(5)
        .collect()
        .await;

    let mut boards = Vec::new();
    for response in responses {
        let board: TrelloBoard = response?.ensure_successful()?.json()?;
        boards.push(board.into_board());
    }

    Ok(Some(boards))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrelloBoard {
    name: String,
    short_link: String,
    url: String,
    lists: Vec<List>,
    cards: Vec<TrelloCard>,
}

impl TrelloBoard {
    fn into_board(self) -> Board {
        // Finished cards stay on a board in its "Done" list; they aren't tasks any more.
        let lists: Vec<List> = self
            .lists
            .into_iter()
            .filter(|list| !list.name.trim().eq_ignore_ascii_case("done"))
            .collect();
        let mut cards: Vec<(usize, Card)> = self
            .cards
            .into_iter()
            .filter(|card| !is_divider(&card.name))
            .filter_map(|card| {
                let position = lists.iter().position(|list| list.id == card.id_list)?;

                Some((
                    position,
                    Card {
                        key: format!("T-{}", card.id_short),
                        number: card.id_short,
                        name: card.name,
                        list: lists[position].name.clone(),
                        url: card.short_url,
                        agent_project: None,
                        links: Links::default(),
                    },
                ))
            })
            .collect();

        // Trello sends cards in board order already; keeping it per list puts them in the board's column order.
        cards.sort_by_key(|(position, _)| *position);

        Board {
            name: self.name,
            short_link: self.short_link,
            url: self.url,
            cards: cards.into_iter().map(|(_, card)| card).collect(),
        }
    }
}

#[derive(Deserialize)]
struct List {
    id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrelloCard {
    name: String,
    short_url: String,
    id_short: u64,
    id_list: String,
}

/// Cards like "---" only separate others in a list; they aren't tasks.
fn is_divider(name: &str) -> bool {
    let name = name.trim();

    !name.is_empty()
        && name
            .chars()
            .all(|character| matches!(character, '-' | '—' | '–' | '=' | '_' | ' '))
}
