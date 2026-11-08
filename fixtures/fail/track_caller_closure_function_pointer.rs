#![feature(closure_track_caller, stmt_expr_attributes)]
// Rust compiles a tracked closure made a function pointer into a program that crashes when it
// calls the pointer, so there is no behavior to match.

pub fn made_a_function_pointer() {
    let tracked = #[track_caller]
    || println!("tracked");
    let pointer: fn() = tracked; //~ ERROR rydshift: a `#[track_caller]` closure made a function pointer, which Rust compiles into a program that crashes when it calls it
    pointer();
}
