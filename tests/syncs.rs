use app::http::handlers::clients::{self, syncs};
use app::models::{Checks, Client, PullRequest, Repo, Task};
use laravel::model::create;
use laravel::process;
use laravel::testing::prelude::*;

const GH_PR_LIST: &str = include_str!("fixtures/gh-pr-list.json");

fn jira_issue(key: &str, title: &str) -> String {
    json!({
        "self": "https://acme.atlassian.net/rest/api/2/issue/10200",
        "key": key,
        "fields": { "summary": title, "status": { "name": "To Do" }, "assignee": null },
    })
    .to_string()
}

#[laravel::test]
async fn open_pull_requests_are_pulled_in_and_matched_to_tickets(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let badge = create!(Task::factory() { client: &client, ticket_key: "ABC-123" }).await?;
    let processes = process::fake()
        .with("gh pr list --repo acme/monorepo *", GH_PR_LIST)
        .with(
            "jira issue view ABC-123 --raw",
            jira_issue("ABC-123", "Attendees can download their badge"),
        )
        .with(
            "jira issue view ABC-200 --raw",
            jira_issue("ABC-200", "Speaker bios on the agenda"),
        )
        .with(
            "jira issue view UTF-8 --raw",
            process::result()
                .error_output("Issue does not exist")
                .exit_code(1),
        );

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect_to(route!(clients::show, &client)?)
        .assert_session_has(
            "status",
            "Synced 4 open pull requests: 4 new, 3 linked to a task, 1 new task from their tickets.",
        );

    let speaker_bios = Task::query()
        .filter(Task::ticket_key.eq("ABC-200"))
        .first()
        .await?
        .expect("ABC-200 was created");
    assert_eq!(speaker_bios.client_id, client.id);
    assert_eq!(speaker_bios.title, "Speaker bios on the agenda");

    let task_of = async |number: i64| -> laravel::Result<Option<i64>> {
        let pull_request = PullRequest::query()
            .filter(PullRequest::repo_id.eq(repo.id))
            .filter(PullRequest::number.eq(number))
            .first()
            .await?
            .expect("the pull request was added");
        Ok(pull_request.task_id)
    };
    assert_eq!(task_of(482).await?, Some(badge.id), "the key in the title");
    assert_eq!(
        task_of(483).await?,
        Some(speaker_bios.id),
        "the key the branch starts with"
    );
    assert_eq!(task_of(484).await?, None, "UTF-8 isn't a ticket");
    assert_eq!(
        task_of(17).await?,
        Some(badge.id),
        "the key in the description"
    );

    app.assert_database_has("pull_requests", json!({ "number": 482, "title": "ABC-123: Attendees can download their badge", "author": "alice" }))
        .await;
    processes.assert_ran_times("jira issue view UTF-8 --raw", 1);

    Ok(())
}

#[laravel::test]
async fn a_ticket_chosen_by_hand_is_kept(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    create!(Task::factory() { client: &client, ticket_key: "ABC-123" }).await?;
    let chosen = Task::factory().for_(Task::client, &client).create().await?;
    let pull_request = create!(PullRequest {
        repo: &repo,
        number: 482,
        task: &chosen
    })
    .await?;
    let _processes = process::fake()
        .with("gh pr list --repo acme/monorepo *", GH_PR_LIST)
        .with(
            "jira issue view ABC-123 --raw",
            jira_issue("ABC-123", "Attendees can download their badge"),
        )
        .with(
            "jira issue view ABC-200 --raw",
            jira_issue("ABC-200", "Speaker bios on the agenda"),
        );

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();

    let pull_request = PullRequest::find_or_fail(pull_request.id).await?;
    assert_eq!(pull_request.task_id, Some(chosen.id));
    assert_eq!(
        pull_request.title.as_deref(),
        Some("ABC-123: Attendees can download their badge")
    );

    Ok(())
}

#[laravel::test]
async fn a_repo_github_cannot_list_is_reported(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    create!(Repo {
        client: &client,
        full_name: "acme/private-thing"
    })
    .await?;
    let _processes = process::fake().with(
        "gh pr list --repo acme/private-thing *",
        process::result()
            .error_output("GraphQL: Could not resolve to a Repository")
            .exit_code(1),
    );

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect()
        .assert_session_where("error", |error: String| {
            error.contains("acme/private-thing")
        });

    app.assert_database_empty("pull_requests").await;

    Ok(())
}

async fn pull_request(repo: &Repo, number: i64) -> laravel::Result<PullRequest> {
    Ok(PullRequest::query()
        .filter(PullRequest::repo_id.eq(repo.id))
        .filter(PullRequest::number.eq(number))
        .first()
        .await?
        .expect("the pull request was added"))
}

#[laravel::test]
async fn syncing_records_checks_reviews_and_drafts(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let _processes = process::fake().with("gh pr list --repo acme/monorepo *", GH_PR_LIST);

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();

    let approved = pull_request(&repo, 482).await?;
    assert_eq!(
        (approved.approvals, approved.checks),
        (2, Some(Checks::Passing))
    );
    let draft = pull_request(&repo, 483).await?;
    assert!(draft.is_draft);
    assert_eq!(draft.checks, Some(Checks::Pending));
    let failing = pull_request(&repo, 484).await?;
    assert!(failing.review_requested);
    assert_eq!(failing.checks, Some(Checks::Failing));

    Ok(())
}

#[laravel::test]
async fn pull_requests_that_are_no_longer_open_are_closed(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let merged = create!(PullRequest {
        repo: &repo,
        number: 400,
        title: "Merged last week"
    })
    .await?;
    let _processes = process::fake()
        .with("gh pr list --repo acme/monorepo *", GH_PR_LIST)
        .with(
            "gh pr view 400 --repo acme/monorepo *",
            gh_view("MERGED", "Merged last week"),
        );

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();

    let merged = PullRequest::find_or_fail(merged.id).await?;
    assert!(!merged.is_open);
    assert_eq!(merged.is_merged, Some(true));
    assert!(pull_request(&repo, 482).await?.is_open);

    Ok(())
}

#[laravel::test]
async fn syncing_refreshes_unfinished_tasks_but_not_done_ones(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let open = create!(Task::factory() { client: &client, ticket_key: "ABC-123", title: "Old title", status: "To Do" }).await?;
    create!(Task::factory() { client: &client, ticket_key: "ABC-50", status: "Done" }).await?;
    let processes = process::fake().with(
        "jira issue view ABC-123 --raw",
        jira_issue("ABC-123", "Attendees can download their badge"),
    );

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();

    assert_eq!(
        Task::find_or_fail(open.id).await?.title,
        "Attendees can download their badge"
    );
    processes.assert_not_ran("jira issue view ABC-50 --raw");

    let client = Client::find_or_fail(client.id).await?;
    assert!(client.synced_at.is_some());
    assert!(!client.is_syncing());

    Ok(())
}

#[laravel::test]
async fn the_sync_tick_syncs_only_clients_that_are_due(app: Application) -> laravel::Result<()> {
    let due = create!(Client::factory() { synced_at: laravel::now().minus(10.minutes()) }).await?;
    create!(Repo {
        client: &due,
        full_name: "acme/monorepo"
    })
    .await?;
    let fresh = Client::factory().create().await?;
    create!(Repo {
        client: &fresh,
        full_name: "acme/fresh"
    })
    .await?;
    let processes = process::fake().with("gh pr list *", "[]");

    app.tick("sync-clients").await?;

    let lists = |repo: &'static str| {
        move |process: &process::Invocation| {
            process.arguments().iter().any(|argument| argument == repo)
        }
    };
    processes.assert_ran_where(lists("acme/monorepo"));
    assert!(
        !processes.ran().iter().any(lists("acme/fresh")),
        "a client synced just now isn't synced again"
    );

    Ok(())
}

#[laravel::test]
async fn opening_a_client_that_is_due_syncs_it_in_the_background(
    app: Application,
) -> laravel::Result<()> {
    let client = create!(Client::factory() { synced_at: None::<laravel::time::Timestamp> }).await?;
    let _processes = process::fake();

    app.get(route!(clients::show, &client)?)
        .await
        .assert_ok()
        .assert_see("Syncing with")
        .assert_see(r#"<meta http-equiv="refresh""#);

    Ok(())
}

fn gh_view(state: &str, title: &str) -> String {
    json!({ "state": state, "title": title, "author": { "login": "alice" } }).to_string()
}

#[laravel::test]
async fn closed_pull_requests_are_asked_about_once(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let added_by_hand = create!(PullRequest {
        repo: &repo,
        number: 339,
        is_open: false
    })
    .await?;
    let abandoned = create!(PullRequest {
        repo: &repo,
        number: 340,
        is_open: false
    })
    .await?;
    let processes = process::fake()
        .with("gh pr list --repo acme/monorepo *", "[]")
        .with(
            "gh pr view 339 --repo acme/monorepo *",
            gh_view("MERGED", "ABC-69: Add the overview report"),
        )
        .with(
            "gh pr view 340 --repo acme/monorepo *",
            gh_view("CLOSED", "Try another approach"),
        );

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();
    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();

    let added_by_hand = PullRequest::find_or_fail(added_by_hand.id).await?;
    assert_eq!(added_by_hand.is_merged, Some(true));
    assert_eq!(
        added_by_hand.title.as_deref(),
        Some("ABC-69: Add the overview report")
    );
    assert_eq!(added_by_hand.author.as_deref(), Some("alice"));
    assert_eq!(
        PullRequest::find_or_fail(abandoned.id).await?.is_merged,
        Some(false)
    );
    let views = processes
        .ran()
        .iter()
        .filter(|process| {
            process
                .arguments()
                .iter()
                .any(|argument| argument == "view")
        })
        .count();
    assert_eq!(
        views, 2,
        "each closed pull request is looked up once, not on every sync"
    );

    Ok(())
}

#[laravel::test]
async fn each_source_records_how_its_sync_went(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    create!(Task::factory() { client: &client, ticket_key: "ABC-123", status: "To Do" }).await?;
    let _processes = process::fake()
        .with("gh pr list --repo acme/monorepo *", "[]")
        .with(
            "jira issue view ABC-123 --raw",
            process::result()
                .error_output("connection refused")
                .exit_code(1),
        );

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();

    let client = Client::find_or_fail(client.id).await?;
    assert!(client.github_synced_at.is_some());
    assert_eq!(client.github_error, None);
    assert!(
        client
            .jira_error
            .as_deref()
            .is_some_and(|error| error.contains("connection refused"))
    );
    assert_eq!(client.jira_synced_at, None);
    assert_eq!(client.syncing_source, None);
    assert!(client.last_sync_started_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_sync_notes_tasks_that_moved_and_drafts_now_ready(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    let repo = create!(Repo {
        client: &client,
        full_name: "acme/monorepo"
    })
    .await?;
    let task = create!(Task::factory() { client: &client, ticket_key: "ABC-123", status: "To Do" })
        .await?;
    let was_draft = create!(PullRequest {
        repo: &repo,
        task: &task,
        number: 482,
        is_draft: true
    })
    .await?;
    let in_review = json!({
        "self": "https://acme.atlassian.net/rest/api/2/issue/10200",
        "key": "ABC-123",
        "fields": { "summary": "Attendees can download their badge", "status": { "name": "In Review" }, "assignee": null },
    })
    .to_string();
    let _processes = process::fake()
        .with("gh pr list --repo acme/monorepo *", GH_PR_LIST)
        .with("jira issue view ABC-123 --raw", in_review)
        .with("jira issue view *", process::result().exit_code(1));

    app.post(route!(syncs::store, &client)?)
        .await
        .assert_redirect();

    let task = Task::find_or_fail(task.id).await?;
    assert_eq!(task.change_note.as_deref(), Some("Moved from To do"));
    assert!(task.changed_at.is_some());
    let ready = PullRequest::find_or_fail(was_draft.id).await?;
    assert!(!ready.is_draft);
    assert_eq!(ready.change_note.as_deref(), Some("was Draft"));
    assert_eq!(ready.branch.as_deref(), Some("badge-download"));

    Ok(())
}
