use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::ReviewThread;

/// An agent's answer to a review thread, and the commit it pushed for it, if any.
#[model]
pub struct ReviewReply {
    pub id: u64,
    pub review_thread_id: u64,
    pub body: String,
    pub commit: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub review_thread: BelongsTo<ReviewThread>,
}

#[factory(ReviewReply)]
pub struct ReviewReplyFactory;

impl ReviewReplyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ReviewReply> {
        create!(ReviewReply {
            review_thread: ReviewThread::factory(),
            body: fake.sentence(),
        })
    }
}
