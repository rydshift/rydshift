//! Covers: fixtures::terminations.
//! `Termination` as a bound: what a program's `main` may give, reported as an exit code, of the
//! standard library's types and of an impl of the crate's.

use std::process::{ExitCode, Termination};

/// What reports itself by its own code.
struct Outcome {
    failed: bool,
}

impl Termination for Outcome {
    fn report(self) -> ExitCode {
        println!("reporting {}", self.failed);
        if self.failed {
            ExitCode::from(3)
        } else {
            ExitCode::SUCCESS
        }
    }
}

fn reported<T: Termination>(value: T) -> ExitCode {
    value.report()
}

pub fn main() {
    println!("{:?}", reported(()));
    println!("{:?}", reported(ExitCode::from(7)));
    println!("{:?}", reported(Outcome { failed: true }));
    println!("{:?}", reported(Outcome { failed: false }));
    println!("{:?}", reported::<Result<(), String>>(Ok(())));
    println!("{}", reported(ExitCode::SUCCESS) == ExitCode::SUCCESS);
}

/// An error a `main` gives is written to standard error as its `Debug`, and fails.
pub fn panic_case_reported_error() {
    println!(
        "{:?}",
        reported::<Result<(), String>>(Err(String::from("refused")))
    );
    panic!("reported");
}
