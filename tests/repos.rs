use app::http::handlers::clients::{self, repos};
use app::models::{Client, Repo};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_repo_can_be_added_to_a_client(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;

    app.post(route!(repos::store, &client)?)
        .form([("full_name", "acme/acme-events")])
        .await
        .assert_redirect_to(route!(clients::show, &client)?);

    app.assert_database_has(
        "repos",
        json!({ "client_id": client.id, "full_name": "acme/acme-events" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn repos_are_written_as_owner_and_name(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;

    app.post(route!(repos::store, &client)?)
        .form([("full_name", "monorepo")])
        .await
        .assert_invalid_in("repo", &["full_name"]);

    app.assert_database_empty("repos").await;

    Ok(())
}

#[laravel::test]
async fn a_repo_can_only_be_added_once(app: Application) -> laravel::Result<()> {
    let repo = Repo::factory().create().await?;
    let other_client = Client::factory().create().await?;

    app.post(route!(repos::store, &other_client)?)
        .form([("full_name", repo.full_name.as_str())])
        .await
        .assert_invalid_in("repo", &["full_name"]);

    Ok(())
}
