use laravel::prelude::*;
use laravel::process;
use serde::{Deserialize, Serialize};

const QUERY: &str = r#"
query($first: String!, $second: String!) {
  first: search(query: $first, type: ISSUE, first: 50) { nodes { ...pull } }
  second: search(query: $second, type: ISSUE, first: 50) { nodes { ...pull } }
}
fragment pull on PullRequest {
  number title url isDraft updatedAt mergeStateStatus reviewDecision headRefName
  author { login }
  repository { nameWithOwner }
  latestReviews(first: 20) { nodes { state } }
  head: commits(last: 1) { nodes { commit { statusCheckRollup { state } } } }
}
"#;

/// Every open pull request in this owner's repos is the owner's to get merged, whoever opened it: mostly agents.
pub const PERSONAL_OWNER: &str = "techenby";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequest {
    pub repository: String,
    pub number: u64,
    pub title: String,
    #[serde(skip_serializing)]
    pub branch: String,
    pub url: String,
    pub author: Option<String>,
    pub is_draft: bool,
    /// Whether it's in one of the user's personal repos rather than a work one.
    pub is_personal: bool,
    /// The agent working on it, such as "Claude", when a running agent's name points at it.
    pub agent: Option<String>,
    pub updated_at: String,
    pub statuses: Vec<Status>,
}

/// One part of where a pull request stands, such as "Checks failing" or "Ready to merge".
#[derive(Debug, Clone, Serialize)]
pub struct Status {
    pub label: String,
    pub tone: Tone,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Neutral,
    Problem,
    Ready,
}

/// Whether a repo like "techenby/sunnyhome" is one of the user's personal ones.
pub fn is_personal(repository: &str) -> bool {
    repository
        .split_once('/')
        .is_some_and(|(owner, _)| owner.eq_ignore_ascii_case(PERSONAL_OWNER))
}

/// Open pull requests the signed-in GitHub user has to get merged: its own, and every one in its personal repos, that
/// moved in the last 30 days.
pub async fn own() -> laravel::Result<Vec<PullRequest>> {
    search(
        "is:pr is:open archived:false author:@me",
        &format!("is:pr is:open archived:false user:{PERSONAL_OWNER}"),
    )
    .await
}

/// Open pull requests the signed-in GitHub user is part of, as author, reviewer, assignee or commenter, that moved in
/// the last 30 days.
pub async fn involving_me() -> laravel::Result<Vec<PullRequest>> {
    search(
        "is:pr is:open archived:false involves:@me",
        "is:pr is:open archived:false review-requested:@me",
    )
    .await
}

/// Both searches' pull requests, each once, most recently updated first.
async fn search(first: &str, second: &str) -> laravel::Result<Vec<PullRequest>> {
    let since = laravel::now().minus(30.days()).format("%Y-%m-%d");
    let query = format!("query={QUERY}");
    let first = format!("first={first} updated:>={since}");
    let second = format!("second={second} updated:>={since}");
    let result = process::run(["gh", "api", "graphql", "-f", &query, "-f", &first, "-f", &second])
        .await?
        .ensure_successful()?;
    let response: Response = serde_json::from_str(&result.output())?;

    let mut pulls: Vec<PullRequest> = Vec::new();
    for pull in response.data.first.nodes.into_iter().chain(response.data.second.nodes) {
        if !pulls.iter().any(|known| known.url == pull.url) {
            pulls.push(pull.into_pull_request());
        }
    }

    pulls.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    Ok(pulls)
}

#[derive(Deserialize)]
struct Response {
    data: Data,
}

#[derive(Deserialize)]
struct Data {
    first: Search,
    second: Search,
}

#[derive(Deserialize)]
struct Search {
    nodes: Vec<Pull>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Pull {
    number: u64,
    title: String,
    url: String,
    is_draft: bool,
    updated_at: String,
    head_ref_name: String,
    merge_state_status: String,
    review_decision: Option<String>,
    author: Option<Login>,
    repository: Repository,
    latest_reviews: Reviews,
    head: Commits,
}

impl Pull {
    fn statuses(&self) -> Vec<Status> {
        let mut statuses = Vec::new();
        let mut add = |label: &str, tone: Tone| {
            statuses.push(Status {
                label: label.to_owned(),
                tone,
            })
        };

        if self.is_draft {
            add("Draft", Tone::Neutral);
        }

        if self.merge_state_status == "DIRTY" {
            add("Merge conflicts", Tone::Problem);
        }

        match self.checks() {
            Some("FAILURE" | "ERROR") => add("Checks failing", Tone::Problem),
            Some("PENDING" | "EXPECTED") => add("Checks running", Tone::Neutral),
            _ => {}
        }

        let approvals = self.approvals();
        match self.review_decision.as_deref() {
            Some("CHANGES_REQUESTED") => add("Changes requested", Tone::Problem),
            Some("REVIEW_REQUIRED") if approvals == 0 => add("Waiting for review", Tone::Neutral),
            _ if approvals == 1 => add("1 approval", Tone::Neutral),
            _ if approvals > 1 => add(&format!("{approvals} approvals"), Tone::Neutral),
            _ => {}
        }

        if self.merge_state_status == "BEHIND" {
            add("Behind base branch", Tone::Neutral);
        }

        // GitHub calls a pull request clean when nothing blocks the button, even with changes requested in a repo that
        // doesn't require reviews.
        let has_problem = statuses.iter().any(|status| status.tone == Tone::Problem);
        if !self.is_draft && !has_problem && self.merge_state_status == "CLEAN" {
            statuses.push(Status {
                label: "Ready to merge".to_owned(),
                tone: Tone::Ready,
            });
        }

        statuses
    }

    /// The combined state of the latest commit's checks, such as "SUCCESS" or "FAILURE", when it has any.
    fn checks(&self) -> Option<&str> {
        self.head
            .nodes
            .last()?
            .commit
            .status_check_rollup
            .as_ref()
            .map(|rollup| rollup.state.as_str())
    }

    fn approvals(&self) -> usize {
        self.latest_reviews
            .nodes
            .iter()
            .filter(|review| review.state == "APPROVED")
            .count()
    }

    fn into_pull_request(self) -> PullRequest {
        let statuses = self.statuses();

        PullRequest {
            is_personal: is_personal(&self.repository.name_with_owner),
            repository: self.repository.name_with_owner,
            number: self.number,
            title: self.title,
            branch: self.head_ref_name,
            url: self.url,
            author: self.author.map(|author| author.login),
            is_draft: self.is_draft,
            agent: None,
            updated_at: self.updated_at,
            statuses,
        }
    }
}

#[derive(Deserialize)]
struct Login {
    login: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repository {
    name_with_owner: String,
}

#[derive(Deserialize)]
struct Reviews {
    nodes: Vec<Review>,
}

#[derive(Deserialize)]
struct Review {
    state: String,
}

#[derive(Deserialize)]
struct Commits {
    nodes: Vec<CommitNode>,
}

#[derive(Deserialize)]
struct CommitNode {
    commit: Commit,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Commit {
    status_check_rollup: Option<Rollup>,
}

#[derive(Deserialize)]
struct Rollup {
    state: String,
}
