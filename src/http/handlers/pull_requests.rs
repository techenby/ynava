use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::links::mentions;
use crate::loaded::Loaded;
use crate::models::{ReviewReply, ReviewThread, ViewedFile};
use crate::{agent_reviews, diff, pull_requests, reviews, solo};

pub async fn index() -> Page {
    let (reviews, own, agents) = tokio::join!(reviews::pending(), pull_requests::own(), solo::running_agents());
    let mut own = Loaded::from("GitHub", own);

    // An agent's name points at its pull request by number, as in "A: T-128/#307".
    let agents = agents.unwrap_or_default();
    for pull in own.ready_mut().into_iter().flatten() {
        let number = format!("#{}", pull.number);
        pull.agent = agents
            .iter()
            .find(|agent| mentions(&agent.name, &number))
            .map(|agent| agent.tool.clone());
    }

    inertia::render(
        "PullRequests/Index",
        props! {
            reviews => Loaded::from("GitHub", reviews),
            ownPullRequests => own,
        },
    )
}

pub async fn show(Params((owner, repo, number)): Params<(String, String, u64)>) -> laravel::Result<Page> {
    if !diff::is_name(&owner) || !diff::is_name(&repo) {
        laravel::abort!(404);
    }

    let repository = format!("{owner}/{repo}");
    let (diff, threads, viewed_files) = tokio::join!(
        diff::of(&repository, number),
        threads_on(&repository, number),
        ViewedFile::query()
            .filter(ViewedFile::repository.eq(&repository) & ViewedFile::number.eq(number))
            .get()
    );
    let threads = threads?;
    let viewed_files = viewed_files?;
    let head = diff.as_ref().ok().map(|diff| diff.pull_request.head.clone());
    let written_at: Vec<(u64, String, String)> = threads
        .iter()
        .map(|thread| (thread.id, thread.path.clone(), thread.commit.clone()))
        .collect();
    let (reviewing, comparing) = (repository.clone(), repository.clone());

    Ok(inertia::render(
        "PullRequests/Show",
        props! {
            repository,
            number,
            diff => Loaded::from("GitHub", diff),
            threads,
            viewedFiles => viewed_files,
            reviewer => inertia::defer(async move || {
                Ok::<_, laravel::Error>(Loaded::from("Solo", agent_reviews::reviewer(&reviewing, number).await))
            }),
            outdated => inertia::defer(async move || {
                Ok::<_, laravel::Error>(outdated(&comparing, head.as_deref(), &written_at).await)
            }),
        },
    ))
}

/// The threads whose file has changed since they were written, so their line may no longer say what they're about. A
/// commit GitHub can't compare, such as one force-pushed away, counts as changed.
async fn outdated(repository: &str, head: Option<&str>, threads: &[(u64, String, String)]) -> Vec<u64> {
    let Some(head) = head else { return Vec::new() };
    let mut commits: Vec<&str> = threads
        .iter()
        .map(|(_, _, commit)| commit.as_str())
        .filter(|commit| *commit != head)
        .collect();
    commits.sort_unstable();
    commits.dedup();

    let mut outdated = Vec::new();
    for commit in commits {
        let changed = diff::paths_changed(repository, commit, head).await.ok();
        outdated.extend(
            threads
                .iter()
                .filter(|(_, path, written_at)| {
                    written_at == commit && changed.as_ref().is_none_or(|changed| changed.contains(path))
                })
                .map(|(id, _, _)| *id),
        );
    }

    outdated.sort_unstable();
    outdated
}

async fn threads_on(repository: &str, number: u64) -> laravel::Result<Vec<ReviewThread>> {
    ReviewThread::query()
        .filter(ReviewThread::repository.eq(repository) & ReviewThread::number.eq(number))
        .with(ReviewThread::replies.query(|replies| replies.order_by(ReviewReply::id)))
        .order_by(ReviewThread::id)
        .get()
        .await
}
