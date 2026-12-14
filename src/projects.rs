use std::collections::HashMap;

use laravel::prelude::*;
use laravel::process::Process as Command;
use laravel::stream::{self, StreamExt};

use crate::links::{keys_in, pull_request_in};
use crate::solo::{self, Project, PullRequestReference, TaskReference, Workspace};

/// A task's title and link, by key, for naming what agents work on.
pub struct Task {
    pub title: String,
    pub url: String,
}

/// Give each project its GitHub repo, and each process what its name points at: its tasks and pull request, and for an
/// agent, the first task's title as what it's working on.
pub async fn describe(workspaces: &mut [Workspace], tasks: &HashMap<String, Task>) {
    let paths: Vec<String> = workspaces
        .iter()
        .flat_map(|workspace| &workspace.projects)
        .map(|project| project.path.clone())
        .collect();
    let urls: Vec<Option<String>> = stream::iter(paths)
        .map(|path: String| async move { repository_url(&path).await })
        .buffered(8)
        .collect()
        .await;

    let projects = workspaces.iter_mut().flat_map(|workspace| &mut workspace.projects);
    for (project, url) in projects.zip(urls) {
        for process in &mut project.processes {
            let keys = keys_in(&process.name);

            // Commands keep their own names, like "AC-184 full suite"; agents' names are only references.
            if process.kind == "agent" {
                process.title = keys
                    .iter()
                    .find_map(|key| tasks.get(key))
                    .map(|task| task.title.clone());
            }
            process.tasks = keys
                .into_iter()
                .map(|key| TaskReference {
                    url: tasks.get(&key).map(|task| task.url.clone()),
                    key,
                })
                .collect();
            process.pull_request = pull_request_in(&process.name).map(|number| PullRequestReference {
                label: format!("{} #{number}", repository_name(url.as_deref()).unwrap_or(&project.name)),
                url: url.as_ref().map(|url| format!("{url}/pull/{number}")),
            });
        }

        project.repository_url = url;
    }
}

/// The Solo project whose folder is this GitHub repo, such as "techenby/ynava", with its running processes.
pub async fn for_repository(repository: &str) -> laravel::Result<Option<Project>> {
    let url = format!("https://github.com/{repository}");
    let projects = solo::workspaces()
        .await?
        .into_iter()
        .flat_map(|workspace| workspace.projects);

    for mut project in projects {
        if repository_url(&project.path)
            .await
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(&url))
        {
            project.repository_url = Some(url);
            return Ok(Some(project));
        }
    }

    Ok(None)
}

/// The GitHub address of a folder's `origin` remote, such as https://github.com/acme/monorepo.
async fn repository_url(path: &str) -> Option<String> {
    let result = Command::new(["git", "-C", path, "remote", "get-url", "origin"])
        .timeout(10.seconds())
        .run()
        .await
        .ok()?;
    if result.failed() {
        return None;
    }

    let remote = result.output();
    let remote = remote.trim().trim_end_matches('/');
    let remote = remote.strip_suffix(".git").unwrap_or(remote);
    let repository = remote
        .strip_prefix("git@github.com:")
        .or_else(|| remote.strip_prefix("https://github.com/"))
        .or_else(|| remote.strip_prefix("ssh://git@github.com/"))?;

    Some(format!("https://github.com/{repository}"))
}

fn repository_name(url: Option<&str>) -> Option<&str> {
    url?.rsplit('/').next()
}
