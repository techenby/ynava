use app::models::ViewedFile;
use laravel::model::create;
use laravel::testing::prelude::*;

const PULL_REQUEST: &str = "/pull-requests/techenby/ynava/12";

#[laravel::test]
async fn a_file_is_marked_viewed_as_its_contents_are_now(app: Application) {
    app.post(format!("{PULL_REQUEST}/viewed-files"))
        .from(PULL_REQUEST)
        .json(json!({ "path": "src/app.rs", "sha": "blob1" }))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_has(
        "viewed_files",
        json!({ "repository": "techenby/ynava", "number": 12, "path": "src/app.rs", "sha": "blob1" }),
    )
    .await;
}

#[laravel::test]
async fn viewing_a_file_again_replaces_its_old_mark(app: Application) {
    create!(ViewedFile::factory() { number: 12_u64, sha: "blob1" })
        .await
        .unwrap();
    create!(ViewedFile::factory() { number: 13_u64, sha: "blob1" })
        .await
        .unwrap();

    app.post(format!("{PULL_REQUEST}/viewed-files"))
        .from(PULL_REQUEST)
        .json(json!({ "path": "src/app.rs", "sha": "blob2" }))
        .await
        .assert_redirect_back_without_errors();

    app.assert_database_count("viewed_files", 2).await;
    app.assert_database_has("viewed_files", json!({ "number": 12, "sha": "blob2" }))
        .await;
    app.assert_database_has("viewed_files", json!({ "number": 13, "sha": "blob1" }))
        .await;
}

#[laravel::test]
async fn a_file_can_be_unmarked(app: Application) {
    let viewed = ViewedFile::factory().create().await.unwrap();

    app.delete(format!("/viewed-files/{}", viewed.id))
        .from(PULL_REQUEST)
        .await
        .assert_redirect_back();

    app.assert_model_missing(&viewed).await;
}
