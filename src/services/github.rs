use laravel::prelude::*;
use serde::Deserialize;

use crate::services::cli;

/// An open pull request as `gh pr list` reports it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenPullRequest {
    pub number: i64,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(rename = "headRefName", default)]
    pub branch: String,
    #[serde(default, deserialize_with = "author_login")]
    pub author: Option<String>,
}

/// Every open pull request in `owner/name`, through the `gh` CLI's login on this Mac.
///
/// The error is a message to show the user.
pub async fn open_pull_requests(full_name: &str) -> Result<Vec<OpenPullRequest>, String> {
    let result = cli::command([
        "gh",
        "pr",
        "list",
        "--repo",
        full_name,
        "--state",
        "open",
        "--limit",
        "1000",
        "--json",
        "number,title,body,headRefName,author",
    ])
    .timeout(2.minutes())
    .run()
    .await
    .map_err(|error| cli::describe_failure("gh", "brew install gh", &error))?;

    if result.failed() {
        return Err(format!(
            "GitHub couldn't list {full_name}: {}",
            cli::failure_details(&result)
        ));
    }

    serde_json::from_str(&result.output())
        .map_err(|error| format!("Couldn't read GitHub's response for {full_name}: {error}"))
}

fn author_login<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    struct Author {
        login: Option<String>,
    }

    Ok(Option::<Author>::deserialize(deserializer)?.and_then(|author| author.login))
}
