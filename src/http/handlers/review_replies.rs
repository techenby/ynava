use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{Author, ReviewReply, ReviewThread, Status};

#[laravel::input(fills = ReviewReply)]
#[validate(anyone)]
pub struct NewReviewReply {
    #[validate(required, max_length(50000))]
    body: String,
    #[validate(max_length(64))]
    commit: Option<String>,
}

/// Where an agent posts its answer to a thread, from the address its review message gave it.
pub async fn store(
    mut review_thread: ReviewThread,
    Valid(input): Valid<NewReviewReply>,
) -> laravel::Result<(StatusCode, Json<serde_json::Value>)> {
    let reply = create!(ReviewReply {
        review_thread: &review_thread,
        author: Author::Agent,
        ..input
    })
    .await?;

    // A new answer reopens a resolved thread, since it may say something the user hasn't seen...
    update!(review_thread {
        status: Status::Answered,
        resolved_at: None,
    })
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "id": reply.id, "thread": review_thread.id })),
    ))
}
