use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{ReviewThread, Status};
use crate::{agent_reviews, diff, projects, solo};

#[laravel::input]
#[validate(anyone)]
pub struct SendThreads {
    /// Which agent to start when none is working on the pull request yet.
    agent_tool_id: Option<u64>,
}

pub async fn store(
    Params((owner, repo, number)): Params<(String, String, u64)>,
    Valid(input): Valid<SendThreads>,
) -> laravel::Result<Redirect> {
    if !diff::is_name(&owner) || !diff::is_name(&repo) {
        laravel::abort!(404);
    }

    let repository = format!("{owner}/{repo}");
    let drafts = ReviewThread::query()
        .filter(
            ReviewThread::repository.eq(&repository)
                & ReviewThread::number.eq(number)
                & ReviewThread::status.eq(Status::Draft),
        )
        .order_by(ReviewThread::id)
        .get()
        .await?;
    if drafts.is_empty() {
        invalid!(threads => "There are no drafts to send.");
    }

    let (pull, project) = tokio::try_join!(
        diff::pull_request(&repository, number),
        projects::for_repository(&repository)
    )?;
    let Some(project) = project else {
        invalid!(project => format!("No Solo project has {repository} as its folder."));
    };

    let prompt = agent_reviews::prompt(&pull, &drafts)?;
    let agent = match agent_reviews::running_agent(&project, number) {
        Some(agent) => {
            solo::send_input(agent.id, &prompt).await?;
            agent.name.clone()
        }
        None => {
            let Some(agent_tool_id) = input.agent_tool_id else {
                invalid!(agent_tool_id => "No agent is working on this pull request. Pick one to start.");
            };
            let name = agent_reviews::agent_name(number);
            solo::start_agent(project.id, agent_tool_id, Some(&name), Some(&prompt)).await?;
            name
        }
    };

    let ids: Vec<u64> = drafts.iter().map(|thread| thread.id).collect();
    update!(ReviewThread::query().filter(ReviewThread::id.is_in(&ids)) {
        status: Status::Sent,
        sent_to: &agent,
        sent_at: laravel::now(),
    })
    .await?;

    let count = drafts.len();
    inertia::flash(
        "flux:toast",
        json!({ "text": format!("Sent {count} {} to {agent}.", if count == 1 { "draft" } else { "drafts" }) }),
    )?;

    Ok(Redirect::back())
}
