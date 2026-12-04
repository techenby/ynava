use serde::Serialize;

use crate::models::{Client, TaskSource};

/// How one of the client's sources stands in its latest sync.
#[derive(Debug, Serialize)]
pub struct SourceStatus {
    pub name: &'static str,
    /// "syncing", "synced", "failed", or "waiting" for its turn in a sync that's running.
    pub state: &'static str,
    pub error: Option<String>,
}

/// GitHub, Jira and Trello, in the order a sync takes them, for those the client uses. Needs the
/// client's repos and tasks loaded.
#[must_use]
pub fn sources(client: &Client) -> Vec<SourceStatus> {
    let order = ["github", "jira", "trello"];
    let current = client
        .is_syncing()
        .then(|| client.syncing_source.as_deref().unwrap_or("github"));
    let current_index =
        current.and_then(|current| order.iter().position(|source| *source == current));

    let used = [
        (
            "github",
            "GitHub",
            !client.repos.is_empty(),
            &client.github_error,
        ),
        (
            "jira",
            "Jira",
            client
                .tasks
                .iter()
                .any(|task| task.source == TaskSource::Jira),
            &client.jira_error,
        ),
        (
            "trello",
            "Trello",
            client
                .tasks
                .iter()
                .any(|task| task.source == TaskSource::Trello),
            &client.trello_error,
        ),
    ];

    used.into_iter()
        .enumerate()
        .filter(|(_, (_, _, is_used, _))| *is_used)
        .map(|(index, (_, name, _, error))| {
            let state = match current_index {
                Some(current) if index == current => "syncing",
                Some(current) if index > current => "waiting",
                _ if error.is_some() => "failed",
                _ => "synced",
            };

            SourceStatus {
                name,
                state,
                error: error.clone(),
            }
        })
        .collect()
}

/// "Jira, Trello and GitHub", or the client's own few.
#[must_use]
pub fn names(sources: &[SourceStatus]) -> String {
    let names: Vec<&str> = sources.iter().map(|source| source.name).collect();

    match names.as_slice() {
        [] => "Jira, Trello and GitHub".to_owned(),
        [only] => (*only).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
