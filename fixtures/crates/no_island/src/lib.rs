//! A crate opted in to WebAssembly with nothing that needs an island: no island is built.

pub fn doubled(value: u32) -> u32 {
    value * 2
}
