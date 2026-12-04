use serde::Serialize;

use crate::models::{Client, PullRequest, Repo, Signal, Task, TaskStage};

/// What a client's page lists: pull requests that need attention, then tasks grouped by stage, each
/// with its open pull requests.
#[derive(Debug, Serialize)]
pub struct WorkList {
    pub attention: Vec<PullRequestRow>,
    pub groups: Vec<StageGroup>,
    pub task_count: usize,
    pub open_pull_request_count: usize,
    pub attention_count: usize,
    /// Everyone tasks are assigned to, for the assignee filter.
    pub assignees: Vec<String>,
    /// Every open pull request with no task, whatever the filters, to link to a task.
    pub unlinked: Vec<PullRequestRow>,
    /// Whether the filters left nothing to show.
    pub is_empty: bool,
}

/// Which part of the list to show, from the filters above it. "Anyone" and "All" send nothing.
#[laravel::query]
#[derive(Default, Serialize)]
pub struct Filters {
    #[serde(default)]
    pub assignee: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub repo: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct StageGroup {
    pub stage: TaskStage,
    pub label: &'static str,
    pub tasks: Vec<TaskRow>,
}

#[derive(Debug, Serialize)]
pub struct TaskRow {
    pub id: i64,
    pub label: String,
    pub title: String,
    pub url: Option<String>,
    pub assignee: Option<String>,
    pub assignee_avatar_url: Option<String>,
    pub stage: TaskStage,
    pub pull_requests: Vec<PullRequestRow>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PullRequestRow {
    pub id: i64,
    pub repo_name: String,
    pub number: i64,
    pub title: String,
    pub url: String,
    pub author: Option<String>,
    /// "open", "draft", "merged" or "closed", for its icon.
    pub state: &'static str,
    pub signal: Signal,
}

impl WorkList {
    /// Build the list from a client with its repos (and their open pull requests) and its tasks
    /// loaded.
    #[must_use]
    pub fn new(client: &Client, filters: &Filters) -> Self {
        let pull_requests: Vec<(&Repo, &PullRequest)> = client
            .repos
            .iter()
            .flat_map(|repo| {
                repo.pull_requests
                    .iter()
                    .map(move |pull_request| (repo, pull_request))
            })
            .collect();
        let open: Vec<(&Repo, &PullRequest)> = pull_requests
            .iter()
            .copied()
            .filter(|(_, pull_request)| pull_request.is_open)
            .collect();
        let tasks: Vec<&Task> = client
            .tasks
            .iter()
            .filter(|task| task.stage() != TaskStage::Done)
            .collect();

        let mut assignees: Vec<String> = tasks
            .iter()
            .filter_map(|task| task.assignee.clone())
            .collect();
        assignees.sort();
        assignees.dedup();

        let in_repo = |repo: &Repo| filters.repo.is_none_or(|id| id == repo.id);
        let shows_status = |status: &str| {
            filters
                .status
                .as_deref()
                .is_none_or(|shown| shown == status)
        };

        let untracked: Vec<(&Repo, &PullRequest)> = open
            .iter()
            .copied()
            .filter(|(_, pull_request)| pull_request.task_id.is_none())
            .collect();

        let attention: Vec<PullRequestRow> =
            if shows_status("attention") && filters.assignee.is_none() {
                untracked
                    .iter()
                    .filter(|(repo, _)| in_repo(repo))
                    .map(|(repo, pull_request)| PullRequestRow::new(repo, pull_request, None))
                    .collect()
            } else {
                Vec::new()
            };

        let groups = TaskStage::SHOWN
            .into_iter()
            .filter(|stage| shows_status(stage.key()))
            .map(|stage| StageGroup {
                stage,
                label: stage.label(),
                tasks: tasks
                    .iter()
                    .filter(|task| task.stage() == stage)
                    .filter(|task| filters.assignee.is_none() || task.assignee == filters.assignee)
                    .filter_map(|task| {
                        let mut linked: Vec<&(&Repo, &PullRequest)> = pull_requests
                            .iter()
                            .filter(|(_, pull_request)| pull_request.task_id == Some(task.id))
                            .collect();
                        linked.sort_by_key(|(_, pull_request)| pull_request.id);
                        let rows: Vec<PullRequestRow> = linked
                            .iter()
                            .filter(|(repo, _)| in_repo(repo))
                            .map(|(repo, pull_request)| {
                                PullRequestRow::new(repo, pull_request, Some(task))
                            })
                            .collect();

                        (filters.repo.is_none() || !rows.is_empty())
                            .then(|| TaskRow::new(task, rows))
                    })
                    .collect(),
            })
            .collect();

        let groups: Vec<StageGroup> = groups;
        let is_empty = attention.is_empty() && groups.iter().all(|group| group.tasks.is_empty());

        Self {
            unlinked: untracked
                .iter()
                .map(|(repo, pull_request)| PullRequestRow::new(repo, pull_request, None))
                .collect(),
            attention,
            groups,
            task_count: tasks.len(),
            open_pull_request_count: open.len(),
            attention_count: untracked.len(),
            assignees,
            is_empty,
        }
    }
}

impl TaskStage {
    /// How the status filter names the stage.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::InReview => "in_review",
            Self::InProgress => "in_progress",
            Self::ToDo => "to_do",
            Self::Done => "done",
        }
    }
}

impl TaskRow {
    fn new(task: &Task, pull_requests: Vec<PullRequestRow>) -> Self {
        Self {
            id: task.id,
            label: task.label(),
            title: task.title.clone(),
            url: task.url.clone(),
            assignee: task.assignee.clone(),
            assignee_avatar_url: task.assignee_avatar_url.clone(),
            stage: task.stage(),
            pull_requests,
        }
    }
}

impl PullRequestRow {
    fn new(repo: &Repo, pull_request: &PullRequest, task: Option<&Task>) -> Self {
        let title = pull_request.title.clone().unwrap_or_default();

        Self {
            id: pull_request.id,
            repo_name: repo
                .full_name
                .rsplit('/')
                .next()
                .unwrap_or(&repo.full_name)
                .to_owned(),
            number: pull_request.number,
            title: task.map_or(title.clone(), |task| without_key(&title, &task.ticket_key)),
            url: format!(
                "https://github.com/{}/pull/{}",
                repo.full_name, pull_request.number
            ),
            author: pull_request.author.clone(),
            state: match (
                pull_request.is_open,
                pull_request.is_merged,
                pull_request.is_draft,
            ) {
                (false, Some(true), _) => "merged",
                (false, _, _) => "closed",
                (true, _, true) => "draft",
                (true, _, false) => "open",
            },
            signal: pull_request.signal(),
        }
    }
}

/// "Reschedule link" from "AH-214: Reschedule link" or "[AH-214] Reschedule link": under its task,
/// the key says nothing new...
fn without_key(title: &str, key: &str) -> String {
    let rest = title
        .strip_prefix(&format!("[{key}]"))
        .or_else(|| title.strip_prefix(key))
        .map(|rest| rest.trim_start_matches([':', '-', '–', ' ']));

    match rest {
        Some(rest) if !rest.is_empty() => rest.to_owned(),
        _ => title.to_owned(),
    }
}
