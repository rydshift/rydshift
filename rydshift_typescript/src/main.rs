//! The TypeScript back end as a plugin of the driver: it answers the request on its standard
//! input, and with `conformance`, what the conformance runner asks of its output.

use std::process::ExitCode;

use rydshift_ir::plugin::serve;
use rydshift_typescript::TypeScript;
use rydshift_typescript::conformance;

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.split_first() {
        Some((first, rest)) if first == "conformance" => conformance::main(rest),
        _ => serve(|options| TypeScript {
            islands: options.islands,
        }),
    }
}
