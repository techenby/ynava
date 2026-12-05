use laravel::prelude::*;
use serde::Deserialize;

use crate::services::cli;

/// A project in Solo: a folder on this Mac it runs commands and agents in.
#[derive(Debug, Clone, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub path: String,
}

/// The Solo project for a GitHub repo like "acme/monorepo": the one whose folder's `origin`
/// remote is that repo, or else the one whose folder has the repo's name.
pub async fn project_for(full_name: &str) -> Result<Option<Project>, String> {
    let projects: Envelope<ProjectList> =
        run(["solo", "--json", "projects", "list", "--limit", "500"]).await?;
    let projects = projects.data.projects;

    for project in &projects {
        let remote = cli::command(["git", "-C", &project.path, "remote", "get-url", "origin"])
            .timeout(10.seconds())
            .run()
            .await;
        if let Ok(remote) = remote
            && remote.successful()
            && is_remote_for(&remote.output(), full_name)
        {
            return Ok(Some(project.clone()));
        }
    }

    let name = full_name.rsplit('/').next().unwrap_or(full_name);
    Ok(projects.into_iter().find(|project| {
        project
            .path
            .rsplit('/')
            .next()
            .is_some_and(|folder| folder.eq_ignore_ascii_case(name))
    }))
}

/// Start a Claude agent in a Solo project, named like "A: AC-123", with `prompt` as its first turn.
pub async fn start_agent(project: &Project, name: &str, prompt: &str) -> Result<(), String> {
    let agents: Envelope<AgentList> = run(["solo", "--json", "agents", "list"]).await?;
    let Some(agent) = agents
        .data
        .agent_tools
        .into_iter()
        .find(|agent| agent.enabled && agent.tool_type == "claude")
    else {
        return Err(
            "Solo has no Claude agent turned on. Turn one on in Solo's Settings › Agents."
                .to_owned(),
        );
    };

    let project_id = project.id.to_string();
    let agent_id = agent.id.to_string();
    run::<serde_json::Value, _>([
        "solo",
        "--json",
        "processes",
        "spawn",
        "--project-id",
        &project_id,
        "--kind",
        "agent",
        "--agent-tool-id",
        &agent_id,
        "--name",
        name,
        "--arg",
        prompt,
    ])
    .await?;

    Ok(())
}

/// Whether a remote URL, like git@github.com:Acme/monorepo.git, is for the repo "acme/monorepo".
fn is_remote_for(remote: &str, full_name: &str) -> bool {
    let remote = remote.trim().trim_end_matches('/').to_lowercase();
    let remote = remote.strip_suffix(".git").unwrap_or(&remote);
    let full_name = full_name.to_lowercase();

    remote.ends_with(&format!("/{full_name}")) || remote.ends_with(&format!(":{full_name}"))
}

async fn run<T: serde::de::DeserializeOwned, const N: usize>(
    arguments: [&str; N],
) -> Result<T, String> {
    let result = cli::command(arguments)
        .timeout(30.seconds())
        .run()
        .await
        .map_err(|error| cli::describe_failure("solo", "Solo › Settings › Install CLI", &error))?;

    if result.failed() {
        return Err(format!("Solo said: {}", cli::failure_details(&result)));
    }

    serde_json::from_str(&result.output())
        .map_err(|error| format!("Couldn't read Solo's response: {error}"))
}

#[derive(Deserialize)]
struct Envelope<T> {
    data: T,
}

#[derive(Deserialize)]
struct ProjectList {
    projects: Vec<Project>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentList {
    agent_tools: Vec<AgentTool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentTool {
    id: i64,
    tool_type: String,
    enabled: bool,
}
