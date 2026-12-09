use laravel::config::Section;
use laravel::inertia::{self, Page, props};

use crate::config::services::TaskProjects;
use crate::links::Links;
use crate::{jira, pull_requests, solo, trello};

pub async fn index(projects: Section<TaskProjects>) -> laravel::Result<Page> {
    let (mut jira, mut trello, pulls, agents, agent_tools) = tokio::try_join!(
        jira::assigned(),
        trello::boards(),
        pull_requests::involving_me(),
        solo::running_agents(),
        solo::agent_tools(),
    )?;

    for ticket in jira.in_progress.iter_mut().chain(&mut jira.to_do) {
        ticket.links = Links::for_key(&ticket.key, &pulls, &agents);
        ticket.agent_project = projects.for_source(&[ticket.project()]);
    }
    for board in trello.iter_mut().flatten() {
        let agent_project = projects.for_source(&[&board.name, &board.short_link]);
        for card in &mut board.cards {
            card.links = Links::for_key(&card.key, &pulls, &agents);
            card.agent_project = agent_project.clone();
        }
    }

    Ok(inertia::render(
        "Tasks/Index",
        props! { jira => jira, trello => trello, agentTools => agent_tools },
    ))
}
