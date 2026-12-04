use laravel::http::{Next, Request, Response, middleware};
use serde::Serialize;

use crate::models::Client;

/// The rail down the left of every page, for switching between clients.
#[derive(Serialize)]
struct Rail {
    clients: Vec<RailClient>,
    is_home: bool,
    is_settings: bool,
}

#[derive(Serialize)]
struct RailClient {
    id: i64,
    name: String,
    initials: String,
    is_current: bool,
}

#[middleware]
pub async fn share_client_rail(request: Request, next: Next) -> laravel::Result<Response> {
    let path = request.path().to_owned();
    let current_client_id = path
        .strip_prefix("/clients/")
        .and_then(|rest| rest.split('/').next())
        .and_then(|id| id.parse::<i64>().ok());

    let clients = Client::query()
        .order_by(Client::name.asc())
        .get()
        .await?
        .into_iter()
        .map(|client| RailClient {
            is_current: Some(client.id) == current_client_id,
            initials: client.rail_initials(),
            id: client.id,
            name: client.name,
        })
        .collect();

    laravel::view::share(
        "rail",
        Rail {
            clients,
            is_home: path == "/clients",
            is_settings: path.starts_with("/settings"),
        },
    );

    Ok(next.run(request).await)
}
