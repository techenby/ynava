use laravel::prelude::*;
use serde::{Deserialize, Serialize};

/// Where a task comes from.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Jira,
    Trello,
}

/// What an agent working on a task is called in Solo, such as "A: AC-184". Its pull request's number joins the name
/// once it has one, as in "A: AC-184/#343", which is how ynava links running agents to their tasks.
pub fn agent_name(key: &str) -> String {
    format!("A: {key}")
}

/// The first message for an agent working on a task.
pub fn agent_prompt(source: Source, key: &str, title: &str, url: &str) -> String {
    let kind = match source {
        Source::Jira => "Jira ticket",
        Source::Trello => "Trello card",
    };
    let name = agent_name(key);
    let branch = key.to_lowercase();

    format!(
        "Work on {kind} {key}: {title}\n\
         {url}\n\n\
         Use a branch whose name starts with \"{branch}-\", so the pull request links back to {key}.\n\n\
         You're running in Solo as \"{name}\". When you open a pull request, rename this Solo process to \
         \"{name}/#<pull request number>\" if it isn't named that way already."
    )
}
