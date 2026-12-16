#![feature(closure_track_caller, stmt_expr_attributes)]
// A dependency's generic code hands a closure it is handed to `is_sorted_by_key`, which gives it to
// a `Map` that it steps by `next` and by `try_fold`, two lines of the library's that call it.

pub fn sorted() -> bool {
    let tracked = #[track_caller]
    |value: &u8| *value;
    used::sorted(&[1, 2, 3], tracked) //~ ERROR rydshift: the standard library calls this `#[track_caller]` closure from no one place
}
