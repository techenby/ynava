use laravel::config::Section;
use laravel::inertia::{self, Page, props};

use crate::config::services::TaskProjects;
use crate::links::Links;
use crate::loaded::Loaded;
use crate::{jira, pull_requests, solo, trello};

pub async fn index(projects: Section<TaskProjects>) -> Page {
    let (jira, trello, pulls, agents, agent_tools) = tokio::join!(
        jira::assigned(),
        trello::boards(),
        pull_requests::involving_me(),
        solo::running_agents(),
        solo::agent_tools(),
    );
    let mut jira = Loaded::from("Jira", jira);
    let mut trello = Loaded::from("Trello", trello);
    let pulls = Loaded::from("GitHub", pulls);
    let agents = Loaded::from("Solo", agents);

    // Without GitHub or Solo the tasks still show, just without their links or a way to start agents.
    let notices: Vec<&str> = [pulls.error(), agents.error()].into_iter().flatten().collect();
    let running = agents.ready().map(Vec::as_slice).unwrap_or_default();
    let pulls = pulls.ready().map(Vec::as_slice).unwrap_or_default();

    if let Some(jira) = jira.ready_mut() {
        for ticket in jira.in_progress.iter_mut().chain(&mut jira.to_do) {
            ticket.links = Links::for_key(&ticket.key, pulls, running);
            ticket.agent_project = projects.for_source(&[ticket.project()]);
        }
    }
    if let Some(Some(boards)) = trello.ready_mut() {
        for board in boards {
            let agent_project = projects.for_source(&[&board.name, &board.short_link]);
            for card in &mut board.cards {
                card.links = Links::for_key(&card.key, pulls, running);
                card.agent_project = agent_project.clone();
            }
        }
    }

    inertia::render(
        "Tasks/Index",
        props! {
            jira => jira,
            trello => trello,
            agentTools => agent_tools.unwrap_or_default(),
            notices => notices,
        },
    )
}
