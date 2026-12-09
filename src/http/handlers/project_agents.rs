use laravel::inertia;
use laravel::prelude::*;
use serde_json::json;

use crate::solo;

#[laravel::input]
#[validate(anyone)]
pub struct StartAgent {
    agent_tool_id: u64,
}

pub async fn store(Params(project): Params<u64>, Valid(input): Valid<StartAgent>) -> laravel::Result<Redirect> {
    solo::start_agent(project, input.agent_tool_id, None, None).await?;

    inertia::flash("flux:toast", json!({ "text": "Agent started in Solo." }))?;

    Ok(Redirect::back())
}
