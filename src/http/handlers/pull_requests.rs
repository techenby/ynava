use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::links::mentions;
use crate::loaded::Loaded;
use crate::models::ReviewThread;
use crate::{agent_reviews, diff, pull_requests, reviews, solo};

pub async fn index() -> Page {
    let (reviews, own, agents) = tokio::join!(reviews::pending(), pull_requests::own(), solo::running_agents());
    let mut own = Loaded::from("GitHub", own);

    // An agent's name points at its pull request by number, as in "A: T-128/#307".
    let agents = agents.unwrap_or_default();
    for pull in own.ready_mut().into_iter().flatten() {
        let number = format!("#{}", pull.number);
        pull.agent = agents
            .iter()
            .find(|agent| mentions(&agent.name, &number))
            .map(|agent| agent.tool.clone());
    }

    inertia::render(
        "PullRequests/Index",
        props! {
            reviews => Loaded::from("GitHub", reviews),
            ownPullRequests => own,
        },
    )
}

pub async fn show(Params((owner, repo, number)): Params<(String, String, u64)>) -> laravel::Result<Page> {
    if !diff::is_name(&owner) || !diff::is_name(&repo) {
        laravel::abort!(404);
    }

    let repository = format!("{owner}/{repo}");
    let (diff, threads) = tokio::join!(diff::of(&repository, number), threads_on(&repository, number));
    let reviewing = repository.clone();

    Ok(inertia::render(
        "PullRequests/Show",
        props! {
            repository,
            number,
            diff => Loaded::from("GitHub", diff),
            threads => threads?,
            reviewer => inertia::defer(async move || {
                Ok::<_, laravel::Error>(Loaded::from("Solo", agent_reviews::reviewer(&reviewing, number).await))
            }),
        },
    ))
}

async fn threads_on(repository: &str, number: u64) -> laravel::Result<Vec<ReviewThread>> {
    ReviewThread::query()
        .filter(ReviewThread::repository.eq(repository) & ReviewThread::number.eq(number))
        .order_by(ReviewThread::id)
        .get()
        .await
}
