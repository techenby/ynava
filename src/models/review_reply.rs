use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::ReviewThread;

/// Something said on a review thread after it was sent: an agent's answer, with the commit it pushed for it if any, or
/// the user's follow-up.
#[model]
pub struct ReviewReply {
    pub id: u64,
    pub review_thread_id: u64,
    #[default]
    pub author: Author,
    pub body: String,
    pub commit: Option<String>,
    /// When the user's follow-up went to the agent; until then it waits to be sent with the drafts.
    pub sent_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub review_thread: BelongsTo<ReviewThread>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    Agent,
    Me,
}

impl ReviewReply {
    pub fn is_unsent_follow_up(&self) -> bool {
        self.author == Author::Me && self.sent_at.is_none()
    }
}

#[factory(ReviewReply)]
pub struct ReviewReplyFactory;

impl ReviewReplyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ReviewReply> {
        create!(ReviewReply {
            review_thread: ReviewThread::factory(),
            author: Author::Agent,
            body: fake.sentence(),
        })
    }
}
