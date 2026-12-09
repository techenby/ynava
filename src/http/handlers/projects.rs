use laravel::inertia::{self, Page, props};

use crate::solo;

pub async fn index() -> laravel::Result<Page> {
    let (workspaces, agent_tools) = tokio::try_join!(solo::workspaces(), solo::agent_tools())?;

    Ok(inertia::render(
        "Projects/Index",
        props! { workspaces => workspaces, agentTools => agent_tools },
    ))
}
