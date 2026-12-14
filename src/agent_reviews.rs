use std::fmt::Write;

use laravel::prelude::*;
use serde::Serialize;

use crate::diff::PullRequest;
use crate::http::handlers::review_replies;
use crate::links::mentions;
use crate::models::{Author, Kind, ReviewThread, Side, Status};
use crate::projects;
use crate::pull_requests::PERSONAL_OWNER;
use crate::solo::{self, AgentTool, Process};

/// Who a pull request's drafts would go to: the agent in the repo's Solo project whose name points at it, started
/// again if it has stopped, or a new one.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reviewer {
    /// The Solo project whose folder is the repo, when there is one.
    pub project: Option<String>,
    /// The agent whose name points at the pull request, such as "A: AC-30/#351".
    pub agent: Option<String>,
    /// Whether that agent is running now; a stopped one is started again when drafts are sent.
    pub agent_is_running: bool,
    /// The agents that could be started when none has the pull request.
    pub agent_tools: Vec<AgentTool>,
}

pub async fn reviewer(repository: &str, number: u64) -> laravel::Result<Reviewer> {
    let (project, agent_tools) = tokio::try_join!(projects::for_repository(repository), solo::agent_tools())?;
    let agent = match &project {
        Some(project) => agent_for(project.id, number).await?,
        None => None,
    };

    Ok(Reviewer {
        project: project.map(|project| project.name),
        agent_is_running: agent.as_ref().is_some_and(is_running),
        agent: agent.map(|agent| agent.name),
        agent_tools,
    })
}

/// The agent in the project whose name points at the pull request, as in "A: T-128/#307": a running one if there is
/// one, otherwise the most recently started of the stopped ones.
pub async fn agent_for(project_id: u64, number: u64) -> laravel::Result<Option<Process>> {
    let number = format!("#{number}");
    let mut agents: Vec<Process> = solo::processes_in(project_id)
        .await?
        .into_iter()
        .filter(|process| process.kind == "agent" && mentions(&process.name, &number))
        .collect();
    agents.sort_by_key(|agent| (is_running(agent), agent.id));

    Ok(agents.pop())
}

pub fn is_running(agent: &Process) -> bool {
    agent.status == "running"
}

/// What a new agent started on a pull request's review is called in Solo.
pub fn agent_name(number: u64) -> String {
    format!("A: #{number}")
}

/// Whether the agent may change the pull request: it's in one of the user's repos, or the user (or an agent working
/// as them) opened it. Anyone else's is only explained, never pushed to.
pub fn may_change(pull: &PullRequest) -> bool {
    pull.is_personal
        || pull
            .author
            .as_deref()
            .is_some_and(|author| author.eq_ignore_ascii_case(PERSONAL_OWNER))
}

/// The message that hands the drafts to an agent, each under its thread's ID so answers can be matched back.
pub fn prompt(pull: &PullRequest, threads: &[ReviewThread]) -> laravel::Result<String> {
    let example = threads.first().map_or(0, |thread| thread.id);
    let mut prompt = format!(
        "Review from ynava on {}#{}: {}\n{}\nBranch `{}` into `{}`, at commit {}.\n\n{}\n\n\
         Answer every item below. When you've finished one, post your answer to ynava so it shows on that item, \
         at the address the item gives. Send JSON with a \"body\" (your answer, in Markdown) and, when you pushed \
         a change for it, the \"commit\" that made it:\n\n\
         curl -sS -X POST {} -H 'Content-Type: application/json' -H 'Accept: application/json' --data-binary @- <<'JSON'\n\
         {{\"body\": \"...\", \"commit\": \"...\"}}\n\
         JSON\n\n\
         Then give a short summary here too, starting each answer with its number, like \"[{example}]\".",
        pull.repository,
        pull.number,
        pull.title,
        pull.url,
        pull.head_branch,
        pull.base_branch,
        pull.head,
        rules(pull),
        replies_url(example)?,
    );

    for thread in threads {
        let _ = write!(
            prompt,
            "\n\n[{}] {}{} on {}, {}{}. Answer at {}\n{}",
            thread.id,
            if thread.status == Status::Draft {
                ""
            } else {
                "Follow-up on the "
            },
            kind_label(thread.kind),
            thread.path,
            line_label(thread),
            commit_label(thread, pull),
            replies_url(thread.id)?,
            conversation(thread),
        );
    }

    Ok(prompt)
}

/// What an item says: a new draft's text, or for a thread sent before, what's been said so far and the user's new
/// follow-up, so an agent that wasn't there for it still has the whole conversation.
fn conversation(thread: &ReviewThread) -> String {
    if thread.status == Status::Draft {
        return thread.body.trim().to_owned();
    }

    let mut earlier = format!("I wrote: {}", thread.body.trim());
    let mut now = Vec::new();
    for reply in thread.replies.iter() {
        match (reply.author, reply.sent_at.is_some()) {
            (Author::Agent, _) => {
                let _ = write!(earlier, "\nYou answered: {}", reply.body.trim());
            }
            (Author::Me, true) => {
                let _ = write!(earlier, "\nI replied: {}", reply.body.trim());
            }
            (Author::Me, false) => now.push(reply.body.trim()),
        }
    }

    format!("{earlier}\nNow I'm asking: {}", now.join("\n\n"))
}

fn replies_url(thread: u64) -> laravel::Result<String> {
    route!(review_replies::store, thread)
}

fn rules(pull: &PullRequest) -> String {
    if may_change(pull) {
        format!(
            "This pull request is yours to change. Make the changes the comments and suggestions ask for when you \
             agree with them, then commit and push to `{}`, and say which commit made each change. When you \
             disagree, say why instead. Answer questions without changing code, unless the answer shows something \
             is wrong.",
            pull.head_branch,
        )
    } else {
        "This pull request belongs to someone else, so don't change, commit or push anything. Answer each item from \
         the code: explain what it does and why it's that way, and for comments and suggestions, whether you agree."
            .to_owned()
    }
}

fn kind_label(kind: Kind) -> &'static str {
    match kind {
        Kind::Comment => "Comment",
        Kind::Suggestion => "Suggestion",
        Kind::Question => "Question",
    }
}

fn line_label(thread: &ReviewThread) -> String {
    let lines = match thread.start_line {
        Some(start) => format!("lines {start}–{}", thread.line),
        None => format!("line {}", thread.line),
    };

    match thread.side {
        Side::Right => lines,
        Side::Left => format!("{lines} of the old file, which this pull request removes"),
    }
}

fn commit_label(thread: &ReviewThread, pull: &PullRequest) -> String {
    if thread.commit == pull.head {
        String::new()
    } else {
        format!(" as of commit {}", thread.commit)
    }
}
