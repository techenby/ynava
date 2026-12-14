use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::diff;
use crate::models::{Kind, ReviewThread, Side, Status};

#[laravel::input(fills = ReviewThread)]
#[validate(anyone)]
pub struct NewReviewThread {
    #[validate(required, max_length(1000))]
    path: String,
    #[validate(min_value(1))]
    start_line: Option<u32>,
    #[validate(min_value(1))]
    line: u32,
    side: Side,
    #[validate(required, max_length(64))]
    commit: String,
    kind: Kind,
    #[validate(required, max_length(20000))]
    body: String,
}

#[laravel::input(fills = ReviewThread)]
#[validate(anyone)]
pub struct EditReviewThread {
    kind: Kind,
    #[validate(required, max_length(20000))]
    body: String,
}

pub async fn store(
    Params((owner, repo, number)): Params<(String, String, u64)>,
    Valid(input): Valid<NewReviewThread>,
) -> laravel::Result<Redirect> {
    if !diff::is_name(&owner) || !diff::is_name(&repo) {
        laravel::abort!(404);
    }
    if input.start_line.is_some_and(|start| start >= input.line) {
        invalid!(start_line => "A range has to start before its last line.");
    }

    create!(ReviewThread {
        repository: format!("{owner}/{repo}"),
        number,
        status: Status::Draft,
        ..input
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn update(
    mut review_thread: ReviewThread,
    Valid(input): Valid<EditReviewThread>,
) -> laravel::Result<Redirect> {
    update!(review_thread { ..input }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(review_thread: ReviewThread) -> laravel::Result<Redirect> {
    review_thread.delete().await?;

    Ok(Redirect::back())
}
