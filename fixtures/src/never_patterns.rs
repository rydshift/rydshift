//! A never pattern makes an arm impossible without needing a body.

#[expect(
    clippy::empty_loop,
    reason = "rustc lowers the bodyless never-pattern arm to an unreachable loop"
)]
fn value(result: Result<u8, !>) -> u8 {
    match result {
        Ok(value) => value,
        Err(!),
    }
}

pub fn main() {
    println!("{}", value(Ok(7)));
}
