use std::io;

use laravel::prelude::*;
use laravel::process::{Process, ProcessTimedOut};
use serde::Deserialize;

/// The parts of a Jira ticket that ynava keeps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub key: String,
    pub title: String,
    pub status: Option<String>,
    pub assignee: Option<String>,
    pub url: Option<String>,
}

/// Look up a ticket through the `jira` CLI (ankitpokhrel/jira-cli), reusing its login on this Mac.
///
/// The error is a message to show the user.
pub async fn find(key: &str) -> Result<Ticket, String> {
    // Apps opened from Finder get a minimal PATH, so Homebrew's folders are added...
    let path = format!(
        "/opt/homebrew/bin:/usr/local/bin:{}",
        std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".to_owned())
    );

    let result = Process::new(["jira", "issue", "view", key, "--raw"])
        .env("PATH", path)
        .timeout(30.seconds())
        .run()
        .await
        .map_err(|error| describe_failure(&error))?;

    if result.failed() {
        let details = result.error_output();
        let details = if details.trim().is_empty() {
            result.output()
        } else {
            details
        };
        return Err(format!("Jira couldn't load {key}: {}", details.trim()));
    }

    parse_issue(&result.output())
}

/// Read the JSON that `jira issue view --raw` prints, which is Jira's REST API issue response.
pub fn parse_issue(json: &str) -> Result<Ticket, String> {
    let issue: Issue = serde_json::from_str(json)
        .map_err(|error| format!("Couldn't read Jira's response: {error}"))?;

    // `self` is the API address, like https://acme.atlassian.net/rest/api/2/issue/10001...
    let url = issue
        .api_url
        .as_deref()
        .and_then(|api_url| api_url.split_once("/rest/"))
        .map(|(base, _)| format!("{base}/browse/{}", issue.key));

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

fn describe_failure(error: &laravel::Error) -> String {
    if error.downcast_ref::<ProcessTimedOut>().is_some() {
        return "Jira didn't answer within 30 seconds.".to_owned();
    }

    if let Some(io) = error.downcast_ref::<io::Error>()
        && io.kind() == io::ErrorKind::NotFound
    {
        return "The jira CLI isn't installed. Install it with `brew install jira-cli`.".to_owned();
    }

    format!("Couldn't run the jira CLI: {error}")
}

/// Jira sends an empty `displayName` for an unassigned ticket rather than leaving it out...
fn present(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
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
