use laravel::inertia;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::json;

use crate::models::{Author, ReviewReply, ReviewThread, Status};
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
    let threads: Vec<ReviewThread> = ReviewThread::query()
        .filter(ReviewThread::repository.eq(&repository) & ReviewThread::number.eq(number))
        .with(ReviewThread::replies.query(|replies| replies.order_by(ReviewReply::id)))
        .order_by(ReviewThread::id)
        .get()
        .await?
        .into_iter()
        .filter(|thread| thread.status == Status::Draft || thread.replies.iter().any(ReviewReply::is_unsent_follow_up))
        .collect();
    if threads.is_empty() {
        invalid!(threads => "There are no drafts or follow-ups to send.");
    }

    let (pull, project) = tokio::try_join!(
        diff::pull_request(&repository, number),
        projects::for_repository(&repository)
    )?;
    let Some(project) = project else {
        invalid!(project => format!("No Solo project has {repository} as its folder."));
    };

    let prompt = agent_reviews::prompt(&pull, &threads)?;
    let agent = match agent_reviews::agent_for(project.id, number).await? {
        Some(agent) => {
            if !agent_reviews::is_running(&agent) {
                solo::start_and_settle(agent.id).await?;
            }
            solo::send_input(agent.id, &prompt).await?;
            agent.name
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

    let ids: Vec<u64> = threads.iter().map(|thread| thread.id).collect();
    update!(ReviewThread::query().filter(ReviewThread::id.is_in(&ids)) {
        status: Status::Sent,
        sent_to: &agent,
        sent_at: laravel::now(),
        resolved_at: None,
    })
    .await?;
    let follow_ups = ReviewReply::query().filter(
        ReviewReply::review_thread_id.is_in(&ids) & ReviewReply::author.eq(Author::Me) & ReviewReply::sent_at.is_null(),
    );
    update!(follow_ups {
        sent_at: laravel::now()
    })
    .await?;

    let count = threads.len();
    inertia::flash(
        "flux:toast",
        json!({ "text": format!("Sent {count} {} to {agent}.", if count == 1 { "item" } else { "items" }) }),
    )?;

    Ok(Redirect::back())
}
