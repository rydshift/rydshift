#![feature(async_fn_track_caller)]

#[track_caller]
pub async fn tracked() {}
//~^ ERROR rydshift: #[track_caller] on an async function is not supported

pub fn main() {
    let _ = tracked();
}
