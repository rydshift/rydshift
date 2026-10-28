//@ backend: swift
// A deployment that is not a version.
//~? ERROR rydshift: `fifteen` is not a version of macOS: `26.0`

pub fn answer() -> i32 {
    42
}
