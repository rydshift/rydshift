//! The C# back end as a plugin of the driver: it answers the request on its standard input.

use std::process::ExitCode;

use rydshift_csharp::CSharp;
use rydshift_ir::plugin::serve;

fn main() -> ExitCode {
    serve(|_| CSharp)
}
