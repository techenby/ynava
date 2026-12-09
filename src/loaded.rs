use std::io;

use laravel::process::{ProcessFailed, ProcessTimedOut};
use serde::Serialize;

/// What one source, like Jira or GitHub, gave a page: its data, or why it couldn't, so the rest of the page still
/// shows when one source fails.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Loaded<T> {
    Ready(T),
    Failed { error: String },
}

impl<T> Loaded<T> {
    pub fn from(source: &str, result: laravel::Result<T>) -> Self {
        match result {
            Ok(data) => Self::Ready(data),
            Err(error) => {
                tracing::warn!(%error, source, "couldn't load a source");

                Self::Failed {
                    error: describe(source, &error),
                }
            }
        }
    }

    pub fn ready(&self) -> Option<&T> {
        match self {
            Self::Ready(data) => Some(data),
            Self::Failed { .. } => None,
        }
    }

    pub fn into_ready(self) -> Option<T> {
        match self {
            Self::Ready(data) => Some(data),
            Self::Failed { .. } => None,
        }
    }

    pub fn error(&self) -> Option<&str> {
        match self {
            Self::Ready(_) => None,
            Self::Failed { error } => Some(error),
        }
    }

    pub fn ready_mut(&mut self) -> Option<&mut T> {
        match self {
            Self::Ready(data) => Some(data),
            Self::Failed { .. } => None,
        }
    }
}

/// Why a source failed, in a sentence for the page.
fn describe(source: &str, error: &laravel::Error) -> String {
    if let Some(io) = error.downcast_ref::<io::Error>()
        && io.kind() == io::ErrorKind::NotFound
    {
        return format!("{source} isn't installed on this Mac.");
    }

    if error.downcast_ref::<ProcessTimedOut>().is_some() {
        return format!("{source} didn't answer in time.");
    }

    if let Some(failed) = error.downcast_ref::<ProcessFailed>() {
        let result = failed.result();
        let output = result.error_output();
        let output = if output.trim().is_empty() {
            result.output()
        } else {
            output
        };
        let reason = output
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("it failed");

        return format!("{source} said: {reason}");
    }

    format!("Couldn't load {source}: {error}")
}
