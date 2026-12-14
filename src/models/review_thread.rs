use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ReviewReply;

/// Something the user said about one line of a pull request: a comment, a suggested change or a question.
#[model]
pub struct ReviewThread {
    pub id: u64,
    /// The repo it's in, such as "techenby/ynava".
    pub repository: String,
    pub number: u64,
    pub path: String,
    /// The first line when it covers several, such as 12 for lines 12–18; `line` is always the last.
    pub start_line: Option<u32>,
    pub line: u32,
    pub side: Side,
    /// The pull request's head when it was written, so it can tell when its line has changed since.
    pub commit: String,
    pub kind: Kind,
    pub body: String,
    pub status: Status,
    /// The Solo agent it was sent to, such as "A: #12".
    pub sent_to: Option<String>,
    pub sent_at: Option<Timestamp>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub replies: HasMany<ReviewReply>,
}

/// Which side of the diff the line is on: the old file for removed lines, the new file for the rest.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Comment,
    Suggestion,
    Question,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Draft,
    Sent,
    Answered,
}

#[factory(ReviewThread)]
pub struct ReviewThreadFactory;

impl ReviewThreadFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ReviewThread> {
        create!(ReviewThread {
            repository: "techenby/ynava",
            number: 1_u64,
            path: "src/app.rs",
            line: 1_u32,
            side: Side::Right,
            commit: "head",
            kind: Kind::Comment,
            body: fake.sentence(),
            status: Status::Draft,
        })
    }
}
