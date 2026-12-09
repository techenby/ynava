use laravel::process;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn projects_are_grouped_by_workspace_with_their_running_processes(app: Application) {
    let _processes = process::fake()
        .with(
            "solo projects list *",
            solo(json!({ "projects": [
            project(47, 2, "ynava", None),
            project(14, 1, "techenby", None),
            project(18, 2, "vaniam-convene", Some("convene")),
            project(99, 7, "elsewhere", None),
        ] })),
        )
        .with(
            "solo processes list *",
            solo(json!({ "processes": [
            { "id": 434, "name": "Desktop", "kind": "command", "status": "running", "projectId": 47 },
            { "id": 257, "name": "Claude", "kind": "agent", "status": "running", "projectId": 47 },
        ] })),
        )
        .with(
            "solo agents list *",
            solo(json!({ "agentTools": [
            { "id": 3, "name": "Claude", "command": "claude", "enabled": true },
            { "id": 4, "name": "Codex", "command": "codex", "enabled": false },
        ] })),
        )
        .prevent_stray_processes();

    app.get("/projects")
        .await
        .assert_inertia()
        .component("Projects/Index")
        .has_count("workspaces", 3)
        .equals("workspaces.0.name", "TechEnby")
        .equals("workspaces.1.name", "Tighten")
        .equals("workspaces.1.projects.0.name", "convene")
        .equals("workspaces.1.projects.1.name", "ynava")
        .has_count("workspaces.1.projects.1.processes", 2)
        .equals("workspaces.1.projects.1.processes.1.kind", "agent")
        .equals("workspaces.2.name", "Workspace 7")
        .has_count("agentTools", 1)
        .equals("agentTools.0.name", "Claude");
}

#[laravel::test]
async fn starting_an_agent_spawns_it_in_solo(app: Application) {
    let processes = process::fake()
        .with("solo processes spawn *", solo(json!({ "process": { "id": 500 } })))
        .prevent_stray_processes();

    app.post("/projects/47/agents")
        .from("/projects")
        .json(json!({ "agent_tool_id": 3 }))
        .await
        .assert_redirect_back();

    processes.assert_ran_where(|process| {
        process.program() == "solo"
            && process.arguments()
                == [
                    "processes",
                    "spawn",
                    "--project-id",
                    "47",
                    "--kind",
                    "agent",
                    "--agent-tool-id",
                    "3",
                    "--json",
                ]
    });
}

fn solo(data: serde_json::Value) -> String {
    json!({ "ok": true, "data": data }).to_string()
}

fn project(id: u64, workspace: u64, name: &str, display_name: Option<&str>) -> serde_json::Value {
    json!({
        "id": id,
        "workspaceId": workspace,
        "name": name,
        "displayName": display_name,
        "path": format!("/Users/techenby/Sites/{name}"),
    })
}

#[laravel::test]
async fn projects_say_when_solo_isnt_installed(app: Application) {
    let _processes = process::fake()
        .with(
            "solo *",
            process::result().failed_to_start(std::io::ErrorKind::NotFound),
        )
        .prevent_stray_processes();

    app.get("/projects")
        .await
        .assert_inertia()
        .equals("workspaces", json!({ "error": "Solo isn't installed on this Mac." }))
        .has_count("agentTools", 0);
}

fn without_trello() -> Application {
    app::testing::configure()
        .with_env("TRELLO_KEY", "")
        .with_env("TRELLO_TOKEN", "")
        .create()
}

#[laravel::test(app = without_trello)]
async fn running_agents_say_what_theyre_working_on(app: Application) {
    let _processes = process::fake()
        .with(
            "solo projects list *",
            solo(json!({ "projects": [project(5, 2, "monorepo", None), project(47, 2, "ynava", None)] })),
        )
        .with(
            "solo processes list *",
            solo(json!({ "processes": [
                { "id": 1, "name": "M: AC-184/#343", "kind": "agent", "status": "running", "projectId": 5 },
                { "id": 2, "name": "AC-184 full suite", "kind": "command", "status": "running", "projectId": 5 },
                { "id": 3, "name": "Claude", "kind": "agent", "status": "running", "projectId": 47 },
            ] })),
        )
        .with("solo agents list *", solo(json!({ "agentTools": [] })))
        .with("git -C /Users/techenby/Sites/monorepo *", "git@github.com:Vaniam-Group/monorepo.git\n")
        .with("git -C *", process::result().exit_code(2))
        .with("jira issue list *", |process: &laravel::process::Invocation| {
            if process.arguments()[3].to_string_lossy().ends_with(r#""In Progress""#) {
                process::result().output(
                    json!([{ "key": "AC-184", "fields": { "summary": "Define document expiration", "status": { "name": "BA Review" } } }])
                        .to_string(),
                )
            } else {
                process::result().error_output("No result found").exit_code(1)
            }
        })
        .prevent_stray_processes();

    app.get("/projects")
        .await
        .assert_inertia()
        .equals("workspaces.0.projects.0.name", "monorepo")
        .equals(
            "workspaces.0.projects.0.repositoryUrl",
            "https://github.com/Vaniam-Group/monorepo",
        )
        .equals(
            "workspaces.0.projects.0.processes.0.title",
            "Define document expiration",
        )
        .equals(
            "workspaces.0.projects.0.processes.0.tasks",
            json!([{ "key": "AC-184", "url": "https://vaniamgroup-team.atlassian.net/browse/AC-184" }]),
        )
        .equals(
            "workspaces.0.projects.0.processes.0.pullRequest",
            json!({ "label": "monorepo #343", "url": "https://github.com/Vaniam-Group/monorepo/pull/343" }),
        )
        .equals("workspaces.0.projects.0.processes.1.title", Value::Null)
        .equals("workspaces.0.projects.0.processes.1.tasks.0.key", "AC-184")
        .equals("workspaces.0.projects.0.processes.1.pullRequest", Value::Null)
        .equals("workspaces.0.projects.1.repositoryUrl", Value::Null)
        .equals("workspaces.0.projects.1.processes.0.title", Value::Null)
        .has_count("workspaces.0.projects.1.processes.0.tasks", 0);
}
