use laravel::prelude::*;
use serde::Deserialize;

use crate::models::TaskSource;
use crate::services::cli;
use crate::services::tickets::Ticket;

/// Look up a ticket through the `jira` CLI (ankitpokhrel/jira-cli), reusing its login on this Mac.
///
/// The error is a message to show the user.
pub async fn find(key: &str) -> Result<Ticket, String> {
    let result = cli::command(["jira", "issue", "view", key, "--raw"])
        .timeout(30.seconds())
        .run()
        .await
        .map_err(|error| cli::describe_failure("jira", "brew install jira-cli", &error))?;

    if result.failed() {
        return Err(format!(
            "Jira couldn't load {key}: {}",
            cli::failure_details(&result)
        ));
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
        source: TaskSource::Jira,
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
