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

/// The short status shown beside a pull request, like "2 approvals · Checks passing": each part
/// on its own, so only the part that's wrong ("Changes requested") is shown as a problem.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Signal {
    pub parts: Vec<SignalPart>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SignalPart {
    pub text: String,
    pub is_bad: bool,
}

impl Signal {
    /// Adds a part, starting it with a capital so it reads the same wherever it falls in the line.
    pub fn push(&mut self, text: &str, is_bad: bool) {
        let mut chars = text.chars();
        let text = chars
            .next()
            .map(|first| first.to_uppercase().chain(chars).collect())
            .unwrap_or_default();
        self.parts.push(SignalPart { text, is_bad });
    }

    /// The parts as one line, like "2 approvals · Checks passing".
    #[must_use]
    pub fn text(&self) -> String {
        self.parts
            .iter()
            .map(|part| part.text.as_str())
            .collect::<Vec<_>>()
            .join(" · ")
    }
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
    /// When the person last rested on its row: it stays marked while it changed after this.
    pub seen_at: Option<Timestamp>,
    /// Closed and merged pull requests stay under their task, but leave "No task yet"...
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
    /// Whether a sync changed it since the person last looked.
    #[must_use]
    pub fn is_unseen(&self) -> bool {
        self.changed_at
            .is_some_and(|changed_at| self.seen_at.is_none_or(|seen_at| changed_at > seen_at))
    }

    /// What to say beside it: for one with no task, that it has none; otherwise its review and checks.
    #[must_use]
    pub fn signal(&self) -> Signal {
        let mut signal = Signal::default();

        if !self.is_open {
            let text = if self.is_merged == Some(true) {
                "Merged"
            } else {
                "Closed"
            };
            signal.push(text, false);
            return signal;
        }

        if self.task_id.is_none() {
            signal.push("no task linked", false);
        } else if self.is_draft {
            signal.push("draft", false);
        } else if self.changes_requested {
            signal.push("changes requested", true);
        } else if self.approvals > 0 {
            let approvals = format!(
                "{} approval{}",
                self.approvals,
                if self.approvals == 1 { "" } else { "s" }
            );
            signal.push(&approvals, false);
        } else if self.review_requested {
            signal.push("review requested", false);
        }

        match self.checks {
            Some(Checks::Failing) => signal.push("checks failing", true),
            Some(Checks::Passing) if self.task_id.is_some() && !self.is_draft => {
                signal.push("checks passing", false)
            }
            Some(Checks::Pending) if self.task_id.is_some() && !self.is_draft => {
                signal.push("checks running", false)
            }
            _ => {}
        }

        signal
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
