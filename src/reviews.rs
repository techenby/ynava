use laravel::prelude::*;
use laravel::process;
use serde::{Deserialize, Serialize};

const QUERY: &str = r#"
query($personal: String!) {
  viewer { login }
  requested: search(query: "is:pr is:open archived:false review-requested:@me", type: ISSUE, first: 50) { nodes { ...pull } }
  reviewed: search(query: "is:pr is:open archived:false reviewed-by:@me -author:@me", type: ISSUE, first: 50) { nodes { ...pull } }
  personal: search(query: $personal, type: ISSUE, first: 50) { nodes { ...pull } }
}
fragment pull on PullRequest {
  number title url isDraft updatedAt headRefOid
  author { login }
  repository { nameWithOwner }
  reviews(last: 30) { nodes { author { login } commit { oid } } }
  commits(last: 100) { nodes { commit { oid parents { totalCount } author { user { login } } } } }
}
"#;

/// Every open pull request in this owner's repos waits on its owner, whoever opened it: mostly agents.
const PERSONAL_OWNER: &str = "techenby";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingReview {
    pub repository: String,
    pub number: u64,
    pub title: String,
    pub url: String,
    /// The changes since the user's last review when it has one, otherwise the whole pull request.
    pub review_url: String,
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
    Open,
}

/// Open pull requests that want the signed-in GitHub user's review: those it is requested on, those it reviewed that
/// have new commits since, and those in its personal repos that moved in the last 30 days.
pub async fn pending() -> laravel::Result<Vec<PendingReview>> {
    let query = format!("query={QUERY}");
    let since = laravel::now().minus(30.days()).format("%Y-%m-%d");
    let personal = format!("personal=is:pr is:open archived:false user:{PERSONAL_OWNER} updated:>={since}");
    let result = process::run(["gh", "api", "graphql", "-f", &query, "-f", &personal])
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
    personal: Search,
}

impl Data {
    fn pending(self) -> Vec<PendingReview> {
        let login = self.viewer.login;
        let requested = self.requested.nodes.into_iter().map(|pull| (pull, Reason::Requested));
        let updated = self
            .reviewed
            .nodes
            .into_iter()
            .filter(|pull| pull.changed_since_review_by(&login).is_some())
            .map(|pull| (pull, Reason::Updated));
        let personal = self.personal.nodes.into_iter().map(|pull| (pull, Reason::Open));

        let mut pending: Vec<PendingReview> = Vec::new();

        for (pull, reason) in requested.chain(updated).chain(personal) {
            if !pending.iter().any(|review| review.url == pull.url) {
                pending.push(pull.into_pending(reason, &login));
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
    commits: Commits,
}

impl Pull {
    /// The commit the user last reviewed, when someone else has pushed work on top of it since. Merge commits, such as
    /// bringing the base branch in, aren't new work.
    fn changed_since_review_by(&self, login: &str) -> Option<&str> {
        let reviewed = self
            .reviews
            .nodes
            .iter()
            .rev()
            .find(|review| review.author.as_ref().is_some_and(|author| author.login == login))?
            .commit
            .as_ref()?
            .oid
            .as_str();

        if reviewed == self.head_ref_oid {
            return None;
        }

        let commits = &self.commits.nodes;
        let has_new_work = match commits.iter().position(|node| node.commit.oid == reviewed) {
            Some(index) => commits[index + 1..]
                .iter()
                .any(|node| node.commit.is_work_by_someone_but(login)),
            // A force push rewrote the commit away, so there's nothing to tell new work apart by.
            None => true,
        };

        has_new_work.then_some(reviewed)
    }

    fn into_pending(self, reason: Reason, login: &str) -> PendingReview {
        let review_url = match self.changed_since_review_by(login) {
            Some(since) => format!("{}/files/{since}..{}", self.url, self.head_ref_oid),
            None => self.url.clone(),
        };

        PendingReview {
            repository: self.repository.name_with_owner,
            number: self.number,
            title: self.title,
            url: self.url,
            review_url,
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

#[derive(Deserialize)]
struct Commits {
    nodes: Vec<CommitNode>,
}

#[derive(Deserialize)]
struct CommitNode {
    commit: PushedCommit,
}

#[derive(Deserialize)]
struct PushedCommit {
    oid: String,
    parents: Parents,
    author: Option<CommitAuthor>,
}

impl PushedCommit {
    fn is_work_by_someone_but(&self, login: &str) -> bool {
        let is_merge = self.parents.total_count > 1;
        let is_by_login = self
            .author
            .as_ref()
            .and_then(|author| author.user.as_ref())
            .is_some_and(|user| user.login == login);

        !is_merge && !is_by_login
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Parents {
    total_count: u32,
}

#[derive(Deserialize)]
struct CommitAuthor {
    user: Option<Login>,
}
