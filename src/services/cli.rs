use std::io;

use laravel::process::{Process, ProcessTimedOut};

/// A command for a CLI installed with Homebrew, like `jira` or `gh`, or in ~/.local/bin, like `solo`.
///
/// Apps opened from Finder get a minimal PATH, so Homebrew's folders are added...
pub fn command<const N: usize>(arguments: [&str; N]) -> Process {
    let home = std::env::var("HOME").unwrap_or_default();
    let path = format!(
        "/opt/homebrew/bin:/usr/local/bin:{home}/.local/bin:{}",
        std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".to_owned())
    );

    Process::new(arguments).env("PATH", path)
}

/// Explain why a CLI couldn't run, in words for the user.
pub fn describe_failure(program: &str, install: &str, error: &laravel::Error) -> String {
    if error.downcast_ref::<ProcessTimedOut>().is_some() {
        return format!("{program} didn't finish in time.");
    }

    if let Some(io) = error.downcast_ref::<io::Error>()
        && io.kind() == io::ErrorKind::NotFound
    {
        return format!("The {program} CLI isn't installed. Install it with `{install}`.");
    }

    format!("Couldn't run the {program} CLI: {error}")
}

/// The most useful part of a failed command's output.
pub fn failure_details(result: &laravel::process::ProcessResult) -> String {
    let details = result.error_output();
    let details = if details.trim().is_empty() {
        result.output()
    } else {
        details
    };

    details.trim().to_owned()
}
