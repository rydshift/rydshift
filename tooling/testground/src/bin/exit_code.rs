//! Covers: fixtures::bin::binary_exit_code.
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
    println!(
        "first is success: {}",
        status(false, 0) == ExitCode::SUCCESS
    );
    println!(
        "failure is failure: {}",
        ExitCode::FAILURE == ExitCode::from(1)
    );
    status(true, 42)
}
