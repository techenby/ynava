use laravel::prelude::*;

use crate::models::{PullRequest, Repo, Task, TaskSource};
use crate::services::solo;

/// Which of the client's repos to work in, when the task's PRs don't say.
#[laravel::input]
#[validate(anyone)]
pub struct StartAgent {
    repo_id: Option<i64>,
}

/// Start a Claude agent in Solo, in the project for the task's repo, named "A: AC-123" (or
/// "A: T-48" for Trello card 48) and told which ticket to work on.
pub async fn store(
    task: Task,
    session: Session,
    Valid(input): Valid<StartAgent>,
) -> laravel::Result<Redirect> {
    let Some(repo) = repo_for(&task, input.repo_id).await? else {
        session.flash("error", "Add a repo to this client in its settings first.");
        return Ok(Redirect::back());
    };

    let project = match solo::project_for(&repo.full_name).await {
        Ok(Some(project)) => project,
        Ok(None) => {
            session.flash(
                "error",
                format!(
                    "Solo has no project for {}. Add its folder to Solo first.",
                    repo.full_name
                ),
            );
            return Ok(Redirect::back());
        }
        Err(message) => {
            session.flash("error", message);
            return Ok(Redirect::back());
        }
    };

    let name = agent_name(&task);
    match solo::start_agent(&project, &name, &prompt(&task)).await {
        Ok(()) => session.flash(
            "status",
            format!("Started {name} in Solo, in {}.", project.name),
        ),
        Err(message) => session.flash("error", message),
    }

    Ok(Redirect::back())
}

/// "A: AC-123" for a Jira ticket, "A: T-48" for Trello card 48.
#[must_use]
pub fn agent_name(task: &Task) -> String {
    match (task.source, task.card_number) {
        (TaskSource::Jira, _) => format!("A: {}", task.ticket_key),
        (TaskSource::Trello, Some(number)) => format!("A: T-{number}"),
        (TaskSource::Trello, None) => format!("A: T-{}", task.ticket_key),
    }
}

/// The agent's first turn: the ticket, its title and where to read it.
fn prompt(task: &Task) -> String {
    let ticket = match task.source {
        TaskSource::Jira => task.ticket_key.clone(),
        TaskSource::Trello => task.label(),
    };
    let mut prompt = format!("Let's work on {ticket}: {}", task.title);
    if let Some(url) = &task.url {
        prompt.push_str(&format!("\n\n{url}"));
    }
    prompt
}

/// The repo picked in the menu (one of the client's), or else the repo of the task's latest PR,
/// or else the client's only repo.
async fn repo_for(task: &Task, repo_id: Option<i64>) -> laravel::Result<Option<Repo>> {
    let repos = Repo::query()
        .filter(Repo::client_id.eq(task.client_id))
        .get()
        .await?;

    if let Some(id) = repo_id {
        return Ok(repos.into_iter().find(|repo| repo.id == id));
    }

    let latest = PullRequest::query()
        .filter(PullRequest::task_id.eq(task.id))
        .order_by(PullRequest::id.desc())
        .first()
        .await?;
    if let Some(pull_request) = latest {
        return Ok(repos
            .into_iter()
            .find(|repo| repo.id == pull_request.repo_id));
    }

    Ok(match repos.as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    })
}
