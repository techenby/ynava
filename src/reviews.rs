use laravel::process;
use serde::{Deserialize, Serialize};

const QUERY: &str = r#"
query {
  viewer { login }
  requested: search(query: "is:pr is:open archived:false review-requested:@me", type: ISSUE, first: 50) { nodes { ...pull } }
  reviewed: search(query: "is:pr is:open archived:false reviewed-by:@me -author:@me", type: ISSUE, first: 50) { nodes { ...pull } }
}
fragment pull on PullRequest {
  number title url isDraft updatedAt headRefOid
  author { login }
  repository { nameWithOwner }
  reviews(last: 30) { nodes { author { login } commit { oid } } }
}
"#;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingReview {
    pub repository: String,
    pub number: u64,
    pub title: String,
    pub url: String,
    pub author: Option<String>,
    pub is_draft: bool,
    pub updated_at: String,
    pub reason: Reason,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    Requested,
    Updated,
}

/// Open pull requests that want the signed-in GitHub user's review: those it is requested on, and those it reviewed
/// that have new commits since.
pub async fn pending() -> laravel::Result<Vec<PendingReview>> {
    let query = format!("query={QUERY}");
    let result = process::run(["gh", "api", "graphql", "-f", &query])
        .await?
        .ensure_successful()?;
    let response: Response = serde_json::from_str(&result.output())?;

    Ok(response.data.pending())
}

#[derive(Deserialize)]
struct Response {
    data: Data,
}

#[derive(Deserialize)]
struct Data {
    viewer: Login,
    requested: Search,
    reviewed: Search,
}

impl Data {
    fn pending(self) -> Vec<PendingReview> {
        let login = self.viewer.login;
        let mut pending: Vec<PendingReview> = self
            .requested
            .nodes
            .into_iter()
            .map(|pull| pull.into_pending(Reason::Requested))
            .collect();

        for pull in self.reviewed.nodes {
            let already_listed = pending.iter().any(|review| review.url == pull.url);

            if !already_listed && pull.has_changed_since_review_by(&login) {
                pending.push(pull.into_pending(Reason::Updated));
            }
        }

        pending.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        pending
    }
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
    head_ref_oid: String,
    author: Option<Login>,
    repository: Repository,
    reviews: Reviews,
}

impl Pull {
    fn has_changed_since_review_by(&self, login: &str) -> bool {
        let last_reviewed = self
            .reviews
            .nodes
            .iter()
            .rev()
            .find(|review| review.author.as_ref().is_some_and(|author| author.login == login))
            .and_then(|review| review.commit.as_ref());

        last_reviewed.is_some_and(|commit| commit.oid != self.head_ref_oid)
    }

    fn into_pending(self, reason: Reason) -> PendingReview {
        PendingReview {
            repository: self.repository.name_with_owner,
            number: self.number,
            title: self.title,
            url: self.url,
            author: self.author.map(|author| author.login),
            is_draft: self.is_draft,
            updated_at: self.updated_at,
            reason,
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
    author: Option<Login>,
    commit: Option<Commit>,
}

#[derive(Deserialize)]
struct Commit {
    oid: String,
}
