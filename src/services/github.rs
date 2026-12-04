use laravel::prelude::*;
use serde::Deserialize;

use crate::models::Checks;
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
    #[serde(default)]
    pub is_draft: bool,
    /// "APPROVED", "CHANGES_REQUESTED", "REVIEW_REQUIRED", or "" when there's none.
    #[serde(default)]
    pub review_decision: Option<String>,
    #[serde(default)]
    review_requests: Vec<serde_json::Value>,
    #[serde(default)]
    latest_reviews: Vec<Review>,
    #[serde(default)]
    status_check_rollup: Vec<Check>,
}

impl OpenPullRequest {
    /// How many reviewers' latest review approves it.
    #[must_use]
    pub fn approvals(&self) -> i64 {
        self.latest_reviews
            .iter()
            .filter(|review| review.state == "APPROVED")
            .count() as i64
    }

    #[must_use]
    pub fn changes_requested(&self) -> bool {
        self.review_decision.as_deref() == Some("CHANGES_REQUESTED")
    }

    #[must_use]
    pub fn review_requested(&self) -> bool {
        !self.review_requests.is_empty()
    }

    /// Failing if any check failed, pending if any hasn't finished, and passing otherwise.
    #[must_use]
    pub fn checks(&self) -> Option<Checks> {
        if self.status_check_rollup.is_empty() {
            return None;
        }

        let failed = |check: &Check| {
            matches!(
                check.conclusion.as_deref().or(check.state.as_deref()),
                Some(
                    "FAILURE"
                        | "ERROR"
                        | "TIMED_OUT"
                        | "CANCELLED"
                        | "ACTION_REQUIRED"
                        | "STARTUP_FAILURE"
                )
            )
        };
        let unfinished = |check: &Check| {
            check
                .status
                .as_deref()
                .is_some_and(|status| status != "COMPLETED")
                || matches!(check.state.as_deref(), Some("PENDING" | "EXPECTED"))
        };

        if self.status_check_rollup.iter().any(failed) {
            Some(Checks::Failing)
        } else if self.status_check_rollup.iter().any(unfinished) {
            Some(Checks::Pending)
        } else {
            Some(Checks::Passing)
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
struct Review {
    #[serde(default)]
    state: String,
}

/// A check run (`status` and `conclusion`) or a commit status (`state`).
#[derive(Debug, Clone, Deserialize)]
struct Check {
    status: Option<String>,
    conclusion: Option<String>,
    state: Option<String>,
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
        "number,title,body,headRefName,author,isDraft,reviewDecision,reviewRequests,latestReviews,statusCheckRollup",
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

/// One pull request as `gh pr view` reports it.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestDetails {
    pub title: String,
    #[serde(default, deserialize_with = "author_login")]
    pub author: Option<String>,
    #[serde(rename = "headRefName", default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub is_draft: bool,
    /// "OPEN", "MERGED" or "CLOSED".
    state: String,
}

impl PullRequestDetails {
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.state == "OPEN"
    }

    #[must_use]
    pub fn is_merged(&self) -> bool {
        self.state == "MERGED"
    }
}

/// Look up one pull request in `owner/name`. The error is a message to show the user.
pub async fn pull_request(full_name: &str, number: i64) -> Result<PullRequestDetails, String> {
    let number = number.to_string();
    let result = cli::command([
        "gh",
        "pr",
        "view",
        &number,
        "--repo",
        full_name,
        "--json",
        "state,title,author,headRefName,isDraft",
    ])
    .timeout(1.minute())
    .run()
    .await
    .map_err(|error| cli::describe_failure("gh", "brew install gh", &error))?;

    if result.failed() {
        return Err(format!(
            "GitHub couldn't load {full_name} #{number}: {}",
            cli::failure_details(&result)
        ));
    }

    serde_json::from_str(&result.output()).map_err(|error| {
        format!("Couldn't read GitHub's response for {full_name} #{number}: {error}")
    })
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
