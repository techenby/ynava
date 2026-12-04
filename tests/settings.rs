use app::http::handlers::settings;
use app::models::TrelloAccount;
use laravel::testing::prelude::*;

#[laravel::test]
async fn trello_credentials_are_saved_encrypted(app: Application) -> laravel::Result<()> {
    app.put(route!(settings::update)?)
        .form([("api_key", "the-api-key"), ("token", "the-token")])
        .await
        .assert_redirect_to(route!(settings::show)?);

    app.assert_database_missing("trello_accounts", json!({ "api_key": "the-api-key" }))
        .await;
    let account = TrelloAccount::query()
        .first()
        .await?
        .expect("the account was saved");
    assert_eq!(account.api_key.as_str(), "the-api-key");
    assert_eq!(account.token.as_str(), "the-token");

    Ok(())
}

#[laravel::test]
async fn saving_again_replaces_the_trello_credentials(app: Application) -> laravel::Result<()> {
    TrelloAccount::factory().create().await?;

    app.put(route!(settings::update)?)
        .form([("api_key", "new-key"), ("token", "new-token")])
        .await
        .assert_redirect();

    app.assert_database_count("trello_accounts", 1).await;
    let account = TrelloAccount::query()
        .first()
        .await?
        .expect("the account was saved");
    assert_eq!(account.token.as_str(), "new-token");

    Ok(())
}

#[laravel::test]
async fn the_settings_page_says_whether_trello_is_connected(
    app: Application,
) -> laravel::Result<()> {
    app.get(route!(settings::show)?)
        .await
        .assert_inertia()
        .component("Settings/Show")
        .equals("is_trello_connected", false);

    TrelloAccount::factory().create().await?;

    app.get(route!(settings::show)?)
        .await
        .assert_inertia()
        .equals("is_trello_connected", true);

    Ok(())
}
