use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::loaded::Loaded;
use crate::{home, jira, links, pull_requests, reviews, solo, trello};

pub async fn index() -> Page {
    let (reviews, own, jira, trello, involved, agents) = tokio::join!(
        reviews::pending(),
        pull_requests::own(),
        jira::assigned(),
        trello::boards(),
        pull_requests::involving_me(),
        solo::running_agents(),
    );
    let reviews = Loaded::from("GitHub", reviews);
    let own = Loaded::from("GitHub", own);
    let mut jira = Loaded::from("Jira", jira);
    let mut trello = Loaded::from("Trello", trello);
    let involved = Loaded::from("GitHub", involved);
    let agents = Loaded::from("Solo", agents);

    let mut notices: Vec<String> = Vec::new();
    for error in [
        reviews.error(),
        own.error(),
        jira.error(),
        trello.error(),
        involved.error(),
        agents.error(),
    ]
    .into_iter()
    .flatten()
    {
        if !notices.iter().any(|notice| notice == error) {
            notices.push(error.to_owned());
        }
    }

    links::attach(
        jira.ready_mut(),
        trello.ready_mut().and_then(Option::as_mut),
        involved.ready().map(Vec::as_slice).unwrap_or_default(),
        agents.ready().map(Vec::as_slice).unwrap_or_default(),
    );

    let attention = home::needs_attention(
        reviews.ready().map(Vec::as_slice).unwrap_or_default(),
        own.ready().map(Vec::as_slice).unwrap_or_default(),
        jira.ready(),
    );
    let underway = home::underway(jira.into_ready(), trello.into_ready().flatten());

    inertia::render(
        "Home",
        props! {
            attention => attention,
            underway => underway,
            notices => notices,
            loadedAt => laravel::now().format("%Y-%m-%dT%H:%M:%SZ"),
        },
    )
}
