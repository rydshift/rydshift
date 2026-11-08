//! The exact standard-library location handed to a `#[track_caller]` mapping closure.

pub fn main() {}

pub fn panic_case_track_caller_map() {
    let tracked = #[track_caller]
    |value: u8| {
        if value == 1 {
            panic!("tracked map");
        }
        value
    };
    let _value = [1].into_iter().map(tracked).next();
}
