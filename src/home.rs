use serde::Serialize;

use crate::jira::{Ticket, Tickets};
use crate::links::Links;
use crate::pull_requests::{PullRequest, Status, Tone};
use crate::reviews::{PendingReview, Reason};
use crate::trello::Board;

/// Something waiting on the user, from any source: a pull request or a task, with what's wrong and what to do.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Attention {
    pub kind: Kind,
    /// How it's referred to, such as "monorepo #343" or "AC-191".
    pub label: String,
    pub title: String,
    pub url: String,
    pub signal: Status,
    pub action: Option<Action>,
    pub author: Option<String>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    PullRequest,
    Task,
}

#[derive(Debug, Serialize)]
pub struct Action {
    pub label: String,
    pub href: String,
}

/// A task that's under way, with its pull requests and agents.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Underway {
    pub key: String,
    pub title: String,
    pub url: String,
    pub status: String,
    #[serde(flatten)]
    pub links: Links,
}

/// Reviews first, then the user's own pull requests that need fixing, then those ready to merge, then blocked tasks.
pub fn needs_attention(reviews: &[PendingReview], own: &[PullRequest], jira: Option<&Tickets>) -> Vec<Attention> {
    let mut attention: Vec<Attention> = reviews.iter().map(review).collect();

    let problems = own.iter().filter(|pull| has_tone(pull, Tone::Problem));
    attention.extend(problems.map(|pull| {
        let failing = pull.statuses.iter().any(|status| status.label == "Checks failing");
        let signal = Status {
            label: labels_of(pull, Tone::Problem),
            tone: Tone::Problem,
        };

        own_pull(
            pull,
            signal,
            if failing {
                ("View checks", format!("{}/checks", pull.url))
            } else {
                ("Open", pull.url.clone())
            },
        )
    }));

    let ready = own.iter().filter(|pull| has_tone(pull, Tone::Ready));
    attention.extend(ready.map(|pull| {
        let signal = Status {
            label: "Ready to merge".to_owned(),
            tone: Tone::Ready,
        };

        own_pull(pull, signal, ("Merge", pull.url.clone()))
    }));

    let blocked = jira
        .into_iter()
        .flat_map(|tickets| &tickets.in_progress)
        .filter(|ticket| ticket.is_blocked);
    attention.extend(blocked.map(blocked_ticket));

    attention
}

/// The user's Jira tickets in progress that aren't blocked, and Trello cards with a pull request or a running agent.
pub fn underway(jira: Option<Tickets>, boards: Option<Vec<Board>>) -> Vec<Underway> {
    let tickets = jira
        .into_iter()
        .flat_map(|tickets| tickets.in_progress)
        .filter(|ticket| !ticket.is_blocked);
    let mut underway: Vec<Underway> = tickets
        .map(|ticket| Underway {
            key: ticket.key,
            title: ticket.summary,
            url: ticket.url,
            status: ticket.status,
            links: ticket.links,
        })
        .collect();

    let cards = boards.into_iter().flatten().flat_map(|board| board.cards);
    underway.extend(
        cards
            .filter(|card| !card.links.pull_requests.is_empty() || !card.links.agents.is_empty())
            .map(|card| Underway {
                key: card.key,
                title: card.name,
                url: card.url,
                status: card.list,
                links: card.links,
            }),
    );

    underway
}

fn review(review: &PendingReview) -> Attention {
    let signal = match review.reason {
        Reason::Updated => Status {
            label: "Changed since your review".to_owned(),
            tone: Tone::Problem,
        },
        Reason::Requested => Status {
            label: "Review requested".to_owned(),
            tone: Tone::Neutral,
        },
    };

    Attention {
        kind: Kind::PullRequest,
        label: pull_label(&review.repository, review.number),
        title: review.title.clone(),
        url: review.url.clone(),
        signal,
        action: Some(Action {
            label: "Review".to_owned(),
            href: review.review_url.clone(),
        }),
        author: review.author.clone(),
    }
}

fn own_pull(pull: &PullRequest, signal: Status, (label, href): (&str, String)) -> Attention {
    Attention {
        kind: Kind::PullRequest,
        label: pull_label(&pull.repository, pull.number),
        title: pull.title.clone(),
        url: pull.url.clone(),
        signal,
        action: Some(Action {
            label: label.to_owned(),
            href,
        }),
        author: pull.author.clone(),
    }
}

fn blocked_ticket(ticket: &Ticket) -> Attention {
    Attention {
        kind: Kind::Task,
        label: ticket.key.clone(),
        title: ticket.summary.clone(),
        url: ticket.url.clone(),
        signal: Status {
            label: ticket.status.clone(),
            tone: Tone::Problem,
        },
        action: None,
        author: None,
    }
}

fn has_tone(pull: &PullRequest, tone: Tone) -> bool {
    pull.statuses.iter().any(|status| status.tone == tone)
}

fn labels_of(pull: &PullRequest, tone: Tone) -> String {
    let labels: Vec<&str> = pull
        .statuses
        .iter()
        .filter(|status| status.tone == tone)
        .map(|status| status.label.as_str())
        .collect();

    labels.join(" · ")
}

/// "monorepo #343" for Vaniam-Group/monorepo's pull request 343.
fn pull_label(repository: &str, number: u64) -> String {
    let name = repository.rsplit('/').next().unwrap_or(repository);

    format!("{name} #{number}")
}
