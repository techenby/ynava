use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Repo, Task};

/// How a pull request's CI checks stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Checks {
    Passing,
    Failing,
    Pending,
}

/// The short status shown beside a pull request, like "2 approvals · checks passing".
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Signal {
    pub text: String,
    pub is_bad: bool,
}

#[model]
pub struct PullRequest {
    pub id: i64,
    pub repo_id: i64,
    pub task_id: Option<i64>,
    pub number: i64,
    pub title: Option<String>,
    /// The GitHub login of whoever opened it.
    pub author: Option<String>,
    pub branch: Option<String>,
    /// When a sync last saw it change, and how, like "was Draft".
    pub changed_at: Option<Timestamp>,
    pub change_note: Option<String>,
    /// Closed and merged pull requests stay under their task, but leave "Needs attention"...
    #[default]
    pub is_open: bool,
    /// Whether a closed pull request was merged; `None` while it's open, or until a sync checks.
    pub is_merged: Option<bool>,
    #[default]
    pub is_draft: bool,
    pub checks: Option<Checks>,
    #[default]
    pub approvals: i64,
    #[default]
    pub changes_requested: bool,
    #[default]
    pub review_requested: bool,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,

    #[belongs_to]
    pub repo: BelongsTo<Repo>,
    #[belongs_to]
    pub task: BelongsTo<Option<Task>>,
}

impl PullRequest {
    /// What to say beside it: for one with no task, that it has none; otherwise its review and checks.
    #[must_use]
    pub fn signal(&self) -> Signal {
        if !self.is_open {
            let text = if self.is_merged == Some(true) {
                "Merged"
            } else {
                "Closed"
            };
            return Signal {
                text: text.to_owned(),
                is_bad: false,
            };
        }

        let mut parts: Vec<String> = Vec::new();

        if self.task_id.is_none() {
            parts.push("no task linked".to_owned());
        } else if self.is_draft {
            parts.push("draft".to_owned());
        } else if self.changes_requested {
            parts.push("changes requested".to_owned());
        } else if self.approvals > 0 {
            parts.push(format!(
                "{} approval{}",
                self.approvals,
                if self.approvals == 1 { "" } else { "s" }
            ));
        } else if self.review_requested {
            parts.push("review requested".to_owned());
        }

        match self.checks {
            Some(Checks::Failing) => parts.push("checks failing".to_owned()),
            Some(Checks::Passing) if self.task_id.is_some() && !self.is_draft => {
                parts.push("checks passing".to_owned())
            }
            Some(Checks::Pending) if self.task_id.is_some() && !self.is_draft => {
                parts.push("checks running".to_owned())
            }
            _ => {}
        }

        let mut text = parts.join(" · ");
        if let Some(first) = text.get(..1) {
            text.replace_range(..1, &first.to_uppercase());
        }

        Signal {
            text,
            is_bad: self.checks == Some(Checks::Failing)
                || (self.task_id.is_some() && self.changes_requested),
        }
    }
}

#[factory(PullRequest)]
pub struct PullRequestFactory;

impl PullRequestFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<PullRequest> {
        create!(PullRequest {
            repo: Repo::factory(),
            number: fake.unique().number(1..=999_999),
        })
    }
}
