use serde::Serialize;

use crate::models::Client;

/// The rail down the left of every page, for switching between clients.
#[derive(Debug, Serialize)]
pub struct Rail {
    pub clients: Vec<RailClient>,
    pub is_home: bool,
    pub is_settings: bool,
}

#[derive(Debug, Serialize)]
pub struct RailClient {
    pub id: i64,
    pub name: String,
    pub initials: String,
    pub is_current: bool,
}

impl Rail {
    /// The rail for the page at `path`, marking where it is.
    pub async fn for_path(path: &str) -> laravel::Result<Self> {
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

        Ok(Self {
            clients,
            is_home: path == "/clients",
            is_settings: path.starts_with("/settings"),
        })
    }
}
