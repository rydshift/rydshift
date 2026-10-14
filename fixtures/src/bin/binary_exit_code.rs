//! A `main` that returns an `ExitCode` ends with that status.

use std::process::ExitCode;

fn status(failed: bool, detail: u8) -> ExitCode {
    if failed {
        ExitCode::from(detail)
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    let first = status(false, 0);
    println!("first is success: {}", first == ExitCode::SUCCESS);
    println!(
        "failure is failure: {}",
        ExitCode::FAILURE == ExitCode::from(1)
    );
    status(true, 42)
}
