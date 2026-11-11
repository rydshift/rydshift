//! The Kotlin back end as a plugin of the driver: it answers the request on its standard input.

use std::process::ExitCode;

use rydshift_ir::plugin::serve;
use rydshift_kotlin::Kotlin;

fn main() -> ExitCode {
    serve(|_| Kotlin)
}
