//! Looks up Jira tickets through ankitpokhrel/jira-cli (`jira issue view KEY --raw`), the same CLI
//! ynava-old used, so it reuses the login already set up on this Mac.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use tokio::process::Command;

/// The parts of a Jira ticket that ynava keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub key: String,
    pub title: String,
    pub status: Option<String>,
    pub assignee: Option<String>,
    pub url: Option<String>,
}

/// Fetches tickets from Jira, or from a fixed list in tests.
#[derive(Debug, Clone)]
pub struct Jira {
    source: Source,
}

#[derive(Debug, Clone)]
enum Source {
    Cli,
    Fake(Arc<HashMap<String, Ticket>>),
}

impl Jira {
    /// Fetch tickets with the `jira` CLI.
    #[must_use]
    pub const fn cli() -> Self {
        Self {
            source: Source::Cli,
        }
    }

    /// Answer from `tickets` without running the CLI; any other key is "not found".
    #[must_use]
    pub fn fake(tickets: impl IntoIterator<Item = Ticket>) -> Self {
        let tickets = tickets
            .into_iter()
            .map(|ticket| (ticket.key.clone(), ticket))
            .collect();
        Self {
            source: Source::Fake(Arc::new(tickets)),
        }
    }

    /// Look up one ticket by its key, e.g. `ABC-123`. The error is a message for the user.
    pub async fn ticket(&self, key: &str) -> Result<Ticket, String> {
        match &self.source {
            Source::Cli => fetch_with_cli(key).await,
            Source::Fake(tickets) => tickets
                .get(key)
                .cloned()
                .ok_or_else(|| format!("Jira couldn't find {key}.")),
        }
    }
}

/// Turn what someone typed or pasted (`abc-123`, or a `.../browse/ABC-123` link) into a ticket key.
#[must_use]
pub fn normalize_key(input: &str) -> Option<String> {
    let input = input.trim();
    let candidate = input.rsplit_once("/browse/").map_or(input, |(_, rest)| {
        rest.split(['?', '#', '/']).next().unwrap_or(rest)
    });
    let key = candidate.to_uppercase();

    let (project, number) = key.split_once('-')?;
    let project_ok = project.starts_with(|c: char| c.is_ascii_alphabetic())
        && project.chars().all(|c| c.is_ascii_alphanumeric());
    let number_ok = !number.is_empty() && number.chars().all(|c| c.is_ascii_digit());

    (project_ok && number_ok).then_some(key)
}

async fn fetch_with_cli(key: &str) -> Result<Ticket, String> {
    // Apps opened from Finder get a minimal PATH, so add Homebrew's folders like ynava-old did.
    let path = format!(
        "/opt/homebrew/bin:/usr/local/bin:{}",
        std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".to_owned())
    );

    let run = Command::new("jira")
        .args(["issue", "view", key, "--raw"])
        .env("PATH", path)
        .kill_on_drop(true)
        .output();

    let output = tokio::time::timeout(Duration::from_secs(30), run)
        .await
        .map_err(|_| "Jira didn't answer within 30 seconds.".to_owned())?
        .map_err(|error| format!("Couldn't run the jira CLI: {error}"))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let details = if stderr.trim().is_empty() {
            stdout.trim()
        } else {
            stderr.trim()
        };
        return Err(format!("Jira couldn't load {key}: {details}"));
    }

    parse_issue(&String::from_utf8_lossy(&output.stdout))
}

#[derive(Deserialize)]
struct Issue {
    key: String,
    #[serde(rename = "self")]
    api_url: Option<String>,
    fields: Fields,
}

#[derive(Deserialize)]
struct Fields {
    summary: Option<String>,
    status: Option<Status>,
    assignee: Option<Assignee>,
}

#[derive(Deserialize)]
struct Status {
    name: Option<String>,
}

#[derive(Deserialize)]
struct Assignee {
    #[serde(rename = "displayName")]
    display_name: Option<String>,
}

/// Read the JSON that `jira issue view --raw` prints (Jira's REST API issue response).
pub fn parse_issue(json: &str) -> Result<Ticket, String> {
    let issue: Issue = serde_json::from_str(json)
        .map_err(|error| format!("Couldn't read Jira's response: {error}"))?;

    // `self` is the API address, e.g. https://acme.atlassian.net/rest/api/2/issue/10001.
    let url = issue
        .api_url
        .as_deref()
        .and_then(|api_url| api_url.split_once("/rest/"))
        .map(|(base, _)| format!("{base}/browse/{}", issue.key));

    let present = |value: Option<String>| value.filter(|value| !value.trim().is_empty());

    Ok(Ticket {
        title: present(issue.fields.summary).unwrap_or_else(|| issue.key.clone()),
        status: present(issue.fields.status.and_then(|status| status.name)),
        assignee: present(
            issue
                .fields
                .assignee
                .and_then(|assignee| assignee.display_name),
        ),
        url,
        key: issue.key,
    })
}

#[cfg(test)]
mod tests {
    use super::{normalize_key, parse_issue};

    #[test]
    fn reads_the_cli_json() {
        let ticket = parse_issue(include_str!("../tests/fixtures/jira-issue-view.json")).unwrap();

        assert_eq!(ticket.key, "ABC-123");
        assert_eq!(ticket.title, "Events: attendees can download their badge");
        assert_eq!(ticket.status.as_deref(), Some("In Progress"));
        assert_eq!(
            ticket.assignee, None,
            "an unassigned ticket has an empty displayName"
        );
        assert_eq!(
            ticket.url.as_deref(),
            Some("https://acme.atlassian.net/browse/ABC-123")
        );
    }

    #[test]
    fn accepts_keys_and_pasted_links() {
        assert_eq!(normalize_key(" abc-123 ").as_deref(), Some("ABC-123"));
        assert_eq!(
            normalize_key("https://acme.atlassian.net/browse/ABC-123?focusedCommentId=1")
                .as_deref(),
            Some("ABC-123")
        );
        assert_eq!(normalize_key("ABC"), None);
        assert_eq!(normalize_key("123-ABC"), None);
    }
}
