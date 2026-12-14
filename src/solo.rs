use laravel::prelude::*;
use laravel::{process, task};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Solo's CLI doesn't list workspaces, so they are named here, in the order Solo shows them.
const WORKSPACES: &[(u64, &str)] = &[(1, "TechEnby"), (2, "Tighten"), (3, "NativePHP")];

#[derive(Debug, Serialize)]
pub struct Workspace {
    pub id: u64,
    pub name: String,
    pub projects: Vec<Project>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: u64,
    #[serde(skip_serializing)]
    workspace_id: u64,
    pub name: String,
    #[serde(skip_serializing)]
    display_name: Option<String>,
    /// The project's folder on this Mac.
    #[serde(skip_serializing, default)]
    pub path: String,
    /// Its repo on GitHub, when its folder's `origin` remote is there.
    #[serde(default)]
    pub repository_url: Option<String>,
    #[serde(default)]
    pub processes: Vec<Process>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Process {
    pub id: u64,
    pub name: String,
    pub kind: String,
    /// Such as "running" or "stopped".
    #[serde(skip_serializing, default)]
    pub status: String,
    #[serde(skip_serializing)]
    project_id: u64,
    #[serde(skip_serializing, default)]
    project_name: String,
    #[serde(skip_serializing, default)]
    command: String,
    /// What it's working on, in words: the title of the first task its name points at.
    #[serde(default)]
    pub title: Option<String>,
    /// The tasks its name points at, such as AC-30 and AC-190 for "A: AC-30/AC-190/#???".
    #[serde(default)]
    pub tasks: Vec<TaskReference>,
    #[serde(default)]
    pub pull_request: Option<PullRequestReference>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TaskReference {
    pub key: String,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PullRequestReference {
    pub label: String,
    pub url: Option<String>,
}

/// An agent running in Solo, such as "M: AC-184/#343" in the monorepo project.
#[derive(Debug, Clone, Serialize)]
pub struct Agent {
    pub name: String,
    pub project: String,
    /// The agent tool it runs, such as "Claude".
    pub tool: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct AgentTool {
    pub id: u64,
    pub name: String,
    #[serde(skip_serializing, default)]
    command: String,
    #[serde(skip_serializing)]
    enabled: bool,
}

/// Solo's projects by workspace, each with the processes running in it.
pub async fn workspaces() -> laravel::Result<Vec<Workspace>> {
    let (projects, processes): (Projects, Processes) = tokio::try_join!(
        solo(&["projects", "list", "--limit", "200"]),
        solo(&["processes", "list", "--status", "running", "--limit", "200"]),
    )?;

    let mut projects = projects.projects;
    for process in processes.processes {
        if let Some(project) = projects.iter_mut().find(|project| project.id == process.project_id) {
            project.processes.push(process);
        }
    }

    let mut workspaces: Vec<Workspace> = Vec::new();
    for mut project in projects {
        if let Some(display_name) = project.display_name.take() {
            project.name = display_name;
        }

        match workspaces
            .iter_mut()
            .find(|workspace| workspace.id == project.workspace_id)
        {
            Some(workspace) => workspace.projects.push(project),
            None => workspaces.push(Workspace {
                id: project.workspace_id,
                name: workspace_name(project.workspace_id),
                projects: vec![project],
            }),
        }
    }

    workspaces.sort_by_key(|workspace| workspace_position(workspace.id));
    for workspace in &mut workspaces {
        workspace.projects.sort_by_key(|project| project.name.to_lowercase());
    }

    Ok(workspaces)
}

pub async fn running_agents() -> laravel::Result<Vec<Agent>> {
    let (processes, agents): (Processes, Agents) = tokio::try_join!(
        solo(&["processes", "list", "--status", "running", "--limit", "200"]),
        solo(&["agents", "list"]),
    )?;

    Ok(processes
        .processes
        .into_iter()
        .filter(|process| process.kind == "agent")
        .map(|process| {
            // Agents started with a first message run as `claude '<message>'`, so the program is the first word.
            let program = process.command.split_whitespace().next().unwrap_or_default();
            let tool = agents
                .agent_tools
                .iter()
                .find(|tool| tool.command == program)
                .map_or_else(|| program.to_owned(), |tool| tool.name.clone());

            Agent {
                tool,
                name: process.name,
                project: process.project_name,
            }
        })
        .collect())
}

/// The agents Solo can start, such as Claude or Codex.
pub async fn agent_tools() -> laravel::Result<Vec<AgentTool>> {
    let agents: Agents = solo(&["agents", "list"]).await?;

    Ok(agents.agent_tools.into_iter().filter(|tool| tool.enabled).collect())
}

/// Start an agent in a project, optionally with a name and a first message.
pub async fn start_agent(
    project_id: u64,
    agent_tool_id: u64,
    name: Option<&str>,
    prompt: Option<&str>,
) -> laravel::Result<()> {
    let project_id = project_id.to_string();
    let agent_tool_id = agent_tool_id.to_string();
    let mut arguments = vec![
        "processes",
        "spawn",
        "--project-id",
        &project_id,
        "--kind",
        "agent",
        "--agent-tool-id",
        &agent_tool_id,
    ];
    if let Some(name) = name {
        arguments.extend(["--name", name]);
    }
    if let Some(prompt) = prompt {
        arguments.extend(["--arg", prompt]);
    }

    solo::<serde_json::Value>(&arguments).await?;

    Ok(())
}

/// Every process in a project, running or stopped.
pub async fn processes_in(project_id: u64) -> laravel::Result<Vec<Process>> {
    let project_id = project_id.to_string();
    let processes: Processes = solo(&["processes", "list", "--project-id", &project_id, "--limit", "200"]).await?;

    Ok(processes.processes)
}

/// Start a stopped process again, and wait until its terminal has settled, so an agent is ready for a message.
pub async fn start_and_settle(process_id: u64) -> laravel::Result<()> {
    let id = process_id.to_string();
    solo::<serde_json::Value>(&["processes", "start", &id]).await?;

    // Nothing says when an agent is ready, so wait until its screen stops changing, for up to 20 seconds...
    let mut last: Option<String> = None;
    for _ in 0..40 {
        task::sleep(500.milliseconds()).await;
        let output: Output = solo(&["processes", "output", &id, "--lines", "40"]).await?;
        if !output.text.trim().is_empty() && last.as_deref() == Some(output.text.as_str()) {
            break;
        }
        last = Some(output.text);
    }

    Ok(())
}

/// Type a message into a running agent and press Enter, as if the user had.
pub async fn send_input(process_id: u64, text: &str) -> laravel::Result<()> {
    let process_id = process_id.to_string();
    solo::<serde_json::Value>(&["processes", "input", &process_id, "--text", text]).await?;

    Ok(())
}

/// The ID of the project with this name, or this display name, in any case.
pub async fn project_named(name: &str) -> laravel::Result<Option<u64>> {
    let projects: Projects = solo(&["projects", "list", "--limit", "200"]).await?;

    Ok(projects
        .projects
        .into_iter()
        .find(|project| {
            project.name.eq_ignore_ascii_case(name)
                || project
                    .display_name
                    .as_deref()
                    .is_some_and(|display| display.eq_ignore_ascii_case(name))
        })
        .map(|project| project.id))
}

async fn solo<T: DeserializeOwned>(arguments: &[&str]) -> laravel::Result<T> {
    let command = ["solo"].iter().chain(arguments).chain(&["--json"]).copied();
    let result = process::run(command).await?.ensure_successful()?;
    let response: Response<T> = serde_json::from_str(&result.output())?;

    Ok(response.data)
}

fn workspace_name(id: u64) -> String {
    WORKSPACES
        .iter()
        .find(|(workspace, _)| *workspace == id)
        .map_or_else(|| format!("Workspace {id}"), |(_, name)| (*name).to_owned())
}

fn workspace_position(id: u64) -> usize {
    WORKSPACES
        .iter()
        .position(|(workspace, _)| *workspace == id)
        .unwrap_or(WORKSPACES.len())
}

#[derive(Deserialize)]
struct Response<T> {
    data: T,
}

#[derive(Deserialize)]
struct Projects {
    projects: Vec<Project>,
}

#[derive(Deserialize)]
struct Output {
    #[serde(default)]
    text: String,
}

#[derive(Deserialize)]
struct Processes {
    processes: Vec<Process>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Agents {
    agent_tools: Vec<AgentTool>,
}
