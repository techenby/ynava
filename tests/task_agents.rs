use app::http::handlers::task_agents;
use app::models::{Client, PullRequest, Repo, Task, TaskSource};
use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

fn solo_projects() -> String {
    json!({
        "ok": true,
        "data": { "projects": [
            { "id": 12, "name": "website", "path": "/Users/me/Sites/website" },
            { "id": 5, "name": "monorepo", "path": "/Users/me/Sites/Acme/mono" },
        ] }
    })
    .to_string()
}

fn solo_agents() -> String {
    json!({
        "ok": true,
        "data": { "agentTools": [
            { "id": 4, "name": "Codex", "toolType": "codex", "enabled": true },
            { "id": 3, "name": "Claude", "toolType": "claude", "enabled": true },
        ] }
    })
    .to_string()
}

fn argument_after(arguments: &[std::ffi::OsString], flag: &str) -> Option<String> {
    let index = arguments.iter().position(|argument| argument == flag)?;
    arguments
        .get(index + 1)
        .map(|argument| argument.to_string_lossy().into_owned())
}

#[laravel::test]
async fn starting_a_task_in_solo_opens_an_agent_in_its_repos_project(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task = create!(Task::factory() {
        client: &client,
        ticket_key: "ABC-123",
        title: "Badge downloads",
        url: "https://acme.atlassian.net/browse/ABC-123",
    })
    .await?;
    let processes = process::fake()
        .with("solo --json projects list *", solo_projects())
        .with(
            "git -C /Users/me/Sites/website remote get-url origin",
            "git@github.com:acme/website.git\n",
        )
        // The folder isn't named after the repo, so it's found by its remote.
        .with(
            "git -C /Users/me/Sites/Acme/mono remote get-url origin",
            "git@github.com:Acme/monorepo.git\n",
        )
        .with("solo --json agents list", solo_agents())
        .with("solo --json processes spawn *", r#"{"ok":true,"data":{}}"#);

    app.post(route!(task_agents::store, &task)?)
        .form([("repo_id", repo.id.to_string())])
        .await
        .assert_redirect();

    let spawned = processes
        .ran()
        .into_iter()
        .find(|process| {
            argument_after(process.arguments(), "spawn").is_some()
                || process
                    .arguments()
                    .iter()
                    .any(|argument| argument == "spawn")
        })
        .expect("an agent was started");
    let arguments = spawned.arguments();
    assert_eq!(
        argument_after(arguments, "--project-id").as_deref(),
        Some("5")
    );
    assert_eq!(
        argument_after(arguments, "--agent-tool-id").as_deref(),
        Some("3")
    );
    assert_eq!(
        argument_after(arguments, "--name").as_deref(),
        Some("A: ABC-123")
    );
    assert_eq!(
        argument_after(arguments, "--arg").as_deref(),
        Some("Let's work on ABC-123: Badge downloads\n\nhttps://acme.atlassian.net/browse/ABC-123")
    );

    Ok(())
}

#[laravel::test]
async fn a_repo_without_a_solo_project_starts_nothing(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/api"
    })
    .await?;
    let task = create!(Task::factory() { client: &client }).await?;
    create!(PullRequest {
        repo: &repo,
        task: &task,
        number: 9
    })
    .await?;
    let processes = process::fake().with("solo --json projects list *", solo_projects());

    app.post(route!(task_agents::store, &task)?)
        .from(&route!(app::http::handlers::clients::show, &client)?)
        .follow_redirects()
        .await
        .assert_see("Solo has no project for");

    assert!(processes.ran().iter().all(|process| {
        !process
            .arguments()
            .iter()
            .any(|argument| argument == "spawn")
    }));

    Ok(())
}

#[laravel::test]
async fn agents_are_named_for_their_ticket(_app: Application) -> laravel::Result<()> {
    let jira = create!(Task::factory() { ticket_key: "AC-123" }).await?;
    let trello = create!(Task::factory() {
        source: TaskSource::Trello,
        ticket_key: "AbCd1234",
        card_number: 48,
    })
    .await?;

    assert_eq!(task_agents::agent_name(&jira), "A: AC-123");
    assert_eq!(task_agents::agent_name(&trello), "A: T-48");

    Ok(())
}
