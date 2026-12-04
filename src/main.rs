//! Run Tasks as a normal Laravel for Rust web server.

use std::process::ExitCode;

fn main() -> ExitCode {
    tasks_desktop::configure().run()
}
