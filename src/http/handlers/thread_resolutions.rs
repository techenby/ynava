use laravel::model::update;
use laravel::prelude::*;

use crate::models::ReviewThread;

pub async fn store(mut review_thread: ReviewThread) -> laravel::Result<Redirect> {
    update!(review_thread {
        resolved_at: laravel::now()
    })
    .await?;

    Ok(Redirect::back())
}

pub async fn destroy(mut review_thread: ReviewThread) -> laravel::Result<Redirect> {
    update!(review_thread { resolved_at: None }).await?;

    Ok(Redirect::back())
}
