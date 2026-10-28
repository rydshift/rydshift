//@ backend: swift
// A deployment older than the oldest version of the Mac the runtime supports.
//~? ERROR rydshift: the deployment `14.0` is older than macOS 15.0, the oldest version the runtime supports

pub fn answer() -> i32 {
    42
}
