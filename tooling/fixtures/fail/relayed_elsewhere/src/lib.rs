#![feature(closure_track_caller, stmt_expr_attributes)]
// A dependency is translated without knowing what this crate hands it, so it cannot tell a
// closure it holds in a field, or calls from several places, where each call of it is.

pub fn held() -> Option<u8> {
    let mut runner = used::Runner {
        call: #[track_caller]
        |value: u8| value,
    };
    runner.run() //~ ERROR rydshift: another crate hands this `#[track_caller]` closure to the standard library
}

pub fn several() -> u8 {
    let tracked = #[track_caller]
    |value: u8| value;
    used::twice(tracked) //~ ERROR rydshift: the standard library calls this `#[track_caller]` closure from no one place
}
