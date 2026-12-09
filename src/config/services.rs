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

/// Which Solo project a task's agents start in, by where the task comes from: a Jira project key, or a Trello board's
/// name or short link, a colon, then the Solo project's name, separated by commas, like "AC:monorepo,SunnyHome:sunny".
#[derive(Debug, Clone, Section)]
pub struct TaskProjects {
    #[env("SOLO_PROJECTS", separator = ",")]
    pub pairs: Vec<String>,
}

impl TaskProjects {
    /// The Solo project for the first of these names of a task's source that is mapped to one.
    pub fn for_source(&self, names: &[&str]) -> Option<String> {
        self.pairs
            .iter()
            .filter_map(|pair| pair.split_once(':'))
            .find(|(source, _)| names.iter().any(|name| name.eq_ignore_ascii_case(source.trim())))
            .map(|(_, project)| project.trim().to_owned())
    }
}
