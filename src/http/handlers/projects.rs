use std::collections::HashMap;

use laravel::inertia::{self, Page, props};

use crate::loaded::Loaded;
use crate::projects::{self, Task};
use crate::{jira, solo, trello};

pub async fn index() -> Page {
    let (workspaces, agent_tools, jira, trello) = tokio::join!(
        solo::workspaces(),
        solo::agent_tools(),
        jira::assigned(),
        trello::boards()
    );
    let mut workspaces = Loaded::from("Solo", workspaces);

    // Agents are named after their tasks, so the tasks' titles say what each is working on.
    let mut tasks: HashMap<String, Task> = HashMap::new();
    if let Ok(jira) = jira {
        for ticket in jira.in_progress.into_iter().chain(jira.to_do) {
            tasks.insert(
                ticket.key,
                Task {
                    title: ticket.summary,
                    url: ticket.url,
                },
            );
        }
    }
    for card in trello
        .ok()
        .flatten()
        .into_iter()
        .flatten()
        .flat_map(|board| board.cards)
    {
        tasks.insert(
            card.key,
            Task {
                title: card.name,
                url: card.url,
            },
        );
    }

    if let Some(workspaces) = workspaces.ready_mut() {
        projects::describe(workspaces, &tasks).await;
    }

    inertia::render(
        "Projects/Index",
        props! {
            workspaces => workspaces,
            agentTools => agent_tools.unwrap_or_default(),
        },
    )
}
