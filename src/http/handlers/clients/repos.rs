use laravel::model::create;
use laravel::prelude::*;
use laravel_rust_tauri::Tauri;

use crate::http::handlers::clients;
use crate::models::{Client, Repo};
use crate::services::desktop;

#[laravel::input(fills = Repo)]
#[validate(anyone, form = "repo")]
pub struct NewRepo {
    #[validate(
        required,
        regex(r"\A[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\z"),
        unique(Repo::full_name),
        label = "repo"
    )]
    full_name: String,
}

pub async fn store(client: Client, Valid(input): Valid<NewRepo>) -> laravel::Result<Redirect> {
    create!(client.repos() { ..input }).await?;

    Ok(redirect!(clients::edit, &client))
}

pub async fn destroy(repo: Repo, tauri: Inject<Tauri>) -> laravel::Result<Redirect> {
    let client_id = repo.client_id;

    let message = format!("Remove {} and its pull requests?", repo.full_name);
    if desktop::confirm(&tauri, "Remove repo", &message).await? {
        repo.delete().await?;
    }

    Ok(redirect!(clients::edit, client_id))
}
