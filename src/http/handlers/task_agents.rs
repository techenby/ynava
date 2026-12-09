use laravel::inertia;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::solo;
use crate::tasks::{self, Source};

#[laravel::input]
#[validate(anyone)]
pub struct StartTaskAgent {
    agent_tool_id: u64,
    source: Source,
    #[validate(required, max_length(255))]
    project: String,
    #[validate(required, max_length(500))]
    title: String,
    #[validate(required, max_length(2000))]
    url: String,
}

pub async fn store(Params(task): Params<String>, Valid(input): Valid<StartTaskAgent>) -> laravel::Result<Redirect> {
    let Some(project) = solo::project_named(&input.project).await? else {
        invalid!(project => format!("Solo has no project named \"{}\". Check SOLO_PROJECTS in .env.", input.project));
    };

    let name = tasks::agent_name(&task);
    let prompt = tasks::agent_prompt(input.source, &task, &input.title, &input.url);
    solo::start_agent(project, input.agent_tool_id, Some(&name), Some(&prompt)).await?;

    inertia::flash(
        "flux:toast",
        json!({ "text": format!("Started {name} in {}.", input.project) }),
    )?;

    Ok(Redirect::back())
}
