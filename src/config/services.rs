use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Trello's API key and token, from trello.com/power-ups/admin, and the boards whose cards are tasks.
#[derive(Debug, Clone, Section)]
pub struct Trello {
    #[env("TRELLO_KEY")]
    pub key: Option<String>,

    #[env("TRELLO_TOKEN")]
    pub token: Option<String>,

    /// Board IDs or short links, as in trello.com/b/{board}/..., separated by commas.
    #[env("TRELLO_BOARDS", separator = ",")]
    pub boards: Vec<String>,
}
