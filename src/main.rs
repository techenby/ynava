//! Run ynava as a normal Laravel for Rust web server.

use std::process::ExitCode;

fn main() -> ExitCode {
    ynava::configure().run()
}
