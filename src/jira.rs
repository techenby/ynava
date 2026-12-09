use laravel::process;
use serde::{Deserialize, Serialize};

use crate::links::Links;

/// The Jira site the `jira` CLI is signed in to. Its list output leaves out ticket links, so they are built from here.
const SITE: &str = "https://vaniamgroup-team.atlassian.net";

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tickets {
    pub in_progress: Vec<Ticket>,
    pub to_do: Vec<Ticket>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub key: String,
    pub summary: String,
    pub status: String,
    pub is_blocked: bool,
    pub url: String,
    /// The Solo project this ticket's agents start in, when its Jira project is mapped to one.
    pub agent_project: Option<String>,
    #[serde(flatten)]
    pub links: Links,
}

/// The signed-in user's Jira tickets that aren't done, through the `jira` CLI's login on this Mac.
pub async fn assigned() -> laravel::Result<Tickets> {
    let (in_progress, to_do) = tokio::try_join!(assigned_in("In Progress"), assigned_in("To Do"))?;

    Ok(Tickets { in_progress, to_do })
}

async fn assigned_in(status_category: &str) -> laravel::Result<Vec<Ticket>> {
    let query = format!(r#"assignee = currentUser() AND statusCategory = "{status_category}""#);
    let result = process::run([
        "jira",
        "issue",
        "list",
        "-q",
        &query,
        "--order-by",
        "rank",
        "--reverse",
        "--raw",
    ])
    .await?;

    // The CLI fails when no ticket matches rather than printing an empty list.
    if result.failed() && result.see_in_error_output("No result found") {
        return Ok(Vec::new());
    }

    let issues: Vec<Issue> = serde_json::from_str(&result.ensure_successful()?.output())?;

    Ok(issues.into_iter().map(Issue::into_ticket).collect())
}

#[derive(Deserialize)]
struct Issue {
    key: String,
    fields: Fields,
}

impl Issue {
    fn into_ticket(self) -> Ticket {
        Ticket {
            url: format!("{SITE}/browse/{}", self.key),
            key: self.key,
            summary: self.fields.summary,
            is_blocked: self.fields.status.name.eq_ignore_ascii_case("blocked"),
            status: self.fields.status.name,
            agent_project: None,
            links: Links::default(),
        }
    }
}

#[derive(Deserialize)]
struct Fields {
    summary: String,
    status: Status,
}

#[derive(Deserialize)]
struct Status {
    name: String,
}

impl Ticket {
    /// The ticket's Jira project, such as "AC" for AC-184.
    pub fn project(&self) -> &str {
        self.key.split_once('-').map_or(&self.key, |(project, _)| project)
    }
}
