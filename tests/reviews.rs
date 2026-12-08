use laravel::process;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn the_home_page_redirects_to_reviews(app: Application) {
    app.get("/").await.assert_redirect_to("/reviews");
}

#[laravel::test]
async fn reviews_lists_requested_and_updated_pull_requests(app: Application) {
    let response = json!({
        "data": {
            "viewer": { "login": "techenby" },
            "requested": { "nodes": [
                pull(1, "2026-12-08T10:00:00Z", "head", &[]),
            ] },
            "reviewed": { "nodes": [
                pull(1, "2026-12-08T10:00:00Z", "head", &[("techenby", "old")]),
                pull(2, "2026-12-08T12:00:00Z", "new", &[("techenby", "old"), ("someone", "new")]),
                pull(3, "2026-12-08T13:00:00Z", "same", &[("techenby", "same")]),
            ] },
        }
    });
    let processes = process::fake()
        .with("gh api graphql *", response.to_string())
        .prevent_stray_processes();

    app.get("/reviews")
        .await
        .assert_inertia()
        .component("Reviews/Index")
        .has_count("reviews", 2)
        .equals("reviews.0.number", 2)
        .equals("reviews.0.reason", "updated")
        .equals("reviews.1.number", 1)
        .equals("reviews.1.reason", "requested");

    processes.assert_ran_where(|process| process.program() == "gh" && process.arguments()[..2] == ["api", "graphql"]);
}

fn pull(number: u64, updated_at: &str, head: &str, reviews: &[(&str, &str)]) -> Value {
    json!({
        "number": number,
        "title": format!("Pull request {number}"),
        "url": format!("https://github.com/acme/app/pull/{number}"),
        "isDraft": false,
        "updatedAt": updated_at,
        "headRefOid": head,
        "author": { "login": "agent" },
        "repository": { "nameWithOwner": "acme/app" },
        "reviews": { "nodes": reviews.iter().map(|(login, oid)| json!({
            "author": { "login": login },
            "commit": { "oid": oid },
        })).collect::<Vec<_>>() },
    })
}
