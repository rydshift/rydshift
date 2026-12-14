//! The Rydshift driver: rustc, run with callbacks that resolve each crate to the Rydshift IR and
//! hand it to a back end.

#![feature(rustc_private)]

extern crate rustc_abi;
extern crate rustc_ast;
extern crate rustc_attr_ir;
extern crate rustc_const_eval;
extern crate rustc_data_structures;
extern crate rustc_driver;
extern crate rustc_hir;
extern crate rustc_hir_pretty;
extern crate rustc_index;
extern crate rustc_infer;
extern crate rustc_interface;
extern crate rustc_lexer;
extern crate rustc_middle;
extern crate rustc_session;
extern crate rustc_span;
extern crate rustc_target;
extern crate rustc_trait_selection;
extern crate rustc_type_ir;

// Linked for the `malloc` it puts in place of the C library's, which nothing names.
#[cfg(any(target_os = "linux", target_os = "macos"))]
extern crate tikv_jemalloc_sys as _;

mod driver;
mod pipeline;
mod resolve;

use std::process::ExitCode;

use driver::wrapper::run_as_wrapper;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    // Cargo runs `RUSTC_WORKSPACE_WRAPPER` as `<wrapper> <path to rustc> <rustc args...>`.
    if args
        .get(1)
        .is_some_and(|program| driver::is_rustc_path(program))
    {
        return run_as_wrapper(&args);
    }
    match driver::Command::parse(&args) {
        Ok(command) => command.run(),
        Err(message) => {
            eprintln!("error: {message}");
            eprintln!();
            eprintln!("{}", driver::USAGE);
            ExitCode::from(2)
        }
    }
}
