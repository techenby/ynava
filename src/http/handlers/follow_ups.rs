use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Author, ReviewReply, ReviewThread};

#[laravel::input(fills = ReviewReply)]
#[validate(anyone)]
pub struct NewFollowUp {
    #[validate(required, max_length(20000))]
    body: String,
}

/// The user's reply on a thread the agent has seen, kept until the next send.
pub async fn store(review_thread: ReviewThread, Valid(input): Valid<NewFollowUp>) -> laravel::Result<Redirect> {
    create!(ReviewReply {
        review_thread: &review_thread,
        author: Author::Me,
        ..input
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(review_reply: ReviewReply) -> laravel::Result<Redirect> {
    if !review_reply.is_unsent_follow_up() {
        laravel::abort!(404);
    }

    review_reply.delete().await?;

    Ok(Redirect::back())
}
