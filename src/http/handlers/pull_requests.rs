use laravel::inertia::{self, Page, props};

use crate::links::mentions;
use crate::loaded::Loaded;
use crate::{pull_requests, reviews, solo};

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
