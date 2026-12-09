use serde::Serialize;

use crate::jira::Tickets;
use crate::pull_requests::PullRequest;
use crate::solo::Agent;
use crate::trello::Board;

/// The open pull requests and running agents that name a task's key, like "AC-184".
#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Links {
    pub pull_requests: Vec<PullRequest>,
    pub agents: Vec<Agent>,
}

impl Links {
    /// A pull request names the key in its title or branch, and an agent in its name, such as "M: AC-184/#343".
    pub fn for_key(key: &str, pulls: &[PullRequest], agents: &[Agent]) -> Self {
        Self {
            pull_requests: pulls
                .iter()
                .filter(|pull| mentions(&pull.title, key) || mentions(&pull.branch, key))
                .cloned()
                .collect(),
            agents: agents
                .iter()
                .filter(|agent| mentions(&agent.name, key))
                .cloned()
                .collect(),
        }
    }
}

/// Give each Jira ticket and Trello card the pull requests and agents that name it.
pub fn attach(jira: Option<&mut Tickets>, boards: Option<&mut Vec<Board>>, pulls: &[PullRequest], agents: &[Agent]) {
    for ticket in jira
        .into_iter()
        .flat_map(|jira| jira.in_progress.iter_mut().chain(&mut jira.to_do))
    {
        ticket.links = Links::for_key(&ticket.key, pulls, agents);
    }
    for card in boards.into_iter().flatten().flat_map(|board| &mut board.cards) {
        card.links = Links::for_key(&card.key, pulls, agents);
    }
}

/// Whether the text names the key as a whole, in any case: "ac-184-document-expiration" names "AC-184", but
/// "AC-1840" doesn't.
pub fn mentions(text: &str, key: &str) -> bool {
    let text = text.to_ascii_lowercase();
    let key = key.to_ascii_lowercase();

    text.match_indices(&key).any(|(start, _)| {
        let before = text[..start].chars().next_back();
        let after = text[start + key.len()..].chars().next();

        !before.is_some_and(|character| character.is_ascii_alphanumeric())
            && !after.is_some_and(|character| character.is_ascii_digit())
    })
}

/// The task keys a name points at, such as ["AC-30", "AC-190"] for "A: AC-30/AC-190/#???".
pub fn keys_in(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_ascii_alphanumeric() && character != '-')
        .filter(|word| {
            word.split_once('-').is_some_and(|(project, number)| {
                !project.is_empty()
                    && project.chars().all(|character| character.is_ascii_uppercase())
                    && !number.is_empty()
                    && number.chars().all(|character| character.is_ascii_digit())
            })
        })
        .map(str::to_owned)
        .collect()
}

/// The pull request number a name points at, such as 343 for "M: AC-184/#343".
pub fn pull_request_in(text: &str) -> Option<u64> {
    text.split('#').skip(1).find_map(|after| {
        let digits: String = after.chars().take_while(char::is_ascii_digit).collect();

        digits.parse().ok()
    })
}
