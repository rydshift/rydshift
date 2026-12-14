//! Covers: fixtures_dependent::private_glue, fixtures_dependency::unasked.
//! A dependency's public type that holds one private to it, held and dropped in this crate's own
//! types; and a dependency reached only for a constant, of which nothing is generated.

use fixtures_dependency::Report;
use fixtures_dependency_constant::LIMIT;

struct Outcome {
    reports: Vec<Report>,
    last: Option<Report>,
}

pub fn main() {
    let outcome = Outcome {
        reports: vec![Report::new("first"), Report::new("second")],
        last: Some(Report::new("last")),
    };
    let messages: Vec<&str> = outcome.reports.iter().map(Report::message).collect();
    println!(
        "{messages:?} {:?}",
        outcome.last.as_ref().map(Report::message)
    );
    drop(outcome);
    println!("limit {LIMIT}");
}
