//! The TypeScript back end as a plugin of the driver: it answers the request on its standard input.

use std::process::ExitCode;

use rydshift_ir::plugin::serve;
use rydshift_typescript::TypeScript;

fn main() -> ExitCode {
    serve(|options| TypeScript {
        islands: options.islands,
    })
}
