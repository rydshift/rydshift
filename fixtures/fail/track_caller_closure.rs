#![feature(closure_track_caller, stmt_expr_attributes)]

pub fn main() {
    let tracked = #[track_caller] || {};
    //~^ ERROR rydshift: #[track_caller] on a closure is not supported
    tracked();
}
