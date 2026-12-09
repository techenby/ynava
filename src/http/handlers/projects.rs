use laravel::inertia::{self, Page, props};

use crate::loaded::Loaded;
use crate::solo;

pub async fn index() -> Page {
    let (workspaces, agent_tools) = tokio::join!(solo::workspaces(), solo::agent_tools());

    inertia::render(
        "Projects/Index",
        props! {
            workspaces => Loaded::from("Solo", workspaces),
            agentTools => agent_tools.unwrap_or_default(),
        },
    )
}
