//@ backend: swift
#![feature(closure_track_caller, stmt_expr_attributes)]
// A `#[track_caller]` closure used other than by a call where it is held: generic code, a
// function pointer and a struct call it with no location, where Rust hands it one.

fn apply(called: impl Fn()) {
    called();
}

pub struct Holder<F> {
    pub held: F,
}

pub fn handed_to_generic_code() {
    let tracked = #[track_caller]
    || println!("tracked");
    apply(tracked); //~ ERROR a `#[track_caller]` closure handed to generic code
}

pub fn made_a_function_pointer() {
    let tracked = #[track_caller]
    || println!("tracked");
    let pointer: fn() = tracked; //~ ERROR a `#[track_caller]` closure made a function pointer or a trait object
    pointer();
}

pub fn held_by_a_struct() {
    let tracked = #[track_caller]
    || println!("tracked");
    let holder = Holder { held: tracked }; //~ ERROR a `#[track_caller]` closure held by a struct or an enum
    (holder.held)();
}
