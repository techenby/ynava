use laravel::inertia::{self, Page, props};

use crate::links::Links;
use crate::{jira, pull_requests, solo, trello};

pub async fn index() -> laravel::Result<Page> {
    let (mut jira, mut trello, pulls, agents) = tokio::try_join!(
        jira::assigned(),
        trello::boards(),
        pull_requests::involving_me(),
        solo::running_agents(),
    )?;

    for ticket in jira.in_progress.iter_mut().chain(&mut jira.to_do) {
        ticket.links = Links::for_key(&ticket.key, &pulls, &agents);
    }
    for card in trello.iter_mut().flatten().flat_map(|board| &mut board.cards) {
        card.links = Links::for_key(&card.key, &pulls, &agents);
    }

    Ok(inertia::render(
        "Tasks/Index",
        props! { jira => jira, trello => trello },
    ))
}
