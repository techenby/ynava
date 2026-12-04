use app::http::handlers::clients;
use app::models::{Client, Repo};
use laravel::testing::prelude::*;
use laravel_rust_tauri::testing::TauriFake;

#[laravel::test]
async fn clients_are_listed_with_their_repo_and_task_counts(
    app: Application,
) -> laravel::Result<()> {
    let client = Client::factory().create().await?;
    Repo::factory()
        .count(2)
        .for_(Repo::client, &client)
        .create()
        .await?;

    app.get(route!(clients::index)?)
        .await
        .assert_inertia()
        .component("Clients/Index")
        .first("clients", |listed| {
            listed
                .equals("name", client.name.as_str())
                .equals("repos_count", 2)
                .equals("tasks_count", 0)
                .etc()
        });

    Ok(())
}

#[laravel::test]
async fn a_client_can_be_added(app: Application) -> laravel::Result<()> {
    app.post(route!(clients::store)?)
        .form([("name", "Acme")])
        .await
        .assert_redirect();

    app.assert_database_has("clients", json!({ "name": "Acme" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn client_names_must_be_unique(app: Application) -> laravel::Result<()> {
    let client = Client::factory().create().await?;

    app.post(route!(clients::store)?)
        .form([("name", client.name.as_str())])
        .await
        .assert_invalid_in("client", &["name"]);

    Ok(())
}

#[laravel::test]
async fn deleting_a_client_asks_first_and_removes_its_repos(
    app: Application,
) -> laravel::Result<()> {
    let tauri = TauriFake::new();
    tauri.script_confirm(false);
    tauri.script_confirm(true);
    app.swap(tauri.handle());
    let client = Client::factory().create().await?;
    let repo = Repo::factory().for_(Repo::client, &client).create().await?;

    app.delete(route!(clients::destroy, &client)?)
        .await
        .assert_redirect();
    app.assert_model_exists(&client).await;

    app.delete(route!(clients::destroy, &client)?)
        .await
        .assert_redirect();
    app.assert_model_missing(&client).await;
    app.assert_model_missing(&repo).await;

    Ok(())
}
