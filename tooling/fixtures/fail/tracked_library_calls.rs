#![feature(closure_track_caller, stmt_expr_attributes)]
// Which of an iterator's methods calls the closure depends on what steps it.

pub fn filtered(values: Vec<u8>) -> usize {
    let tracked = #[track_caller]
    |value: &u8| *value > 1;
    values.into_iter().filter(tracked).count() //~ ERROR rydshift: the standard library calls this `#[track_caller]` closure from no one place
}

fn kept<Call: FnMut(&u8) -> bool>(values: Vec<u8>, call: Call) -> usize {
    values.into_iter().filter(call).count()
}

pub fn relayed(values: Vec<u8>) -> usize {
    let tracked = #[track_caller]
    |value: &u8| *value > 1;
    kept(values, tracked) //~ ERROR rydshift: the standard library calls this `#[track_caller]` closure from no one place
}
