//! Setting items aside for the island takes a build that has one.
//~? ERROR rydshift: `[island]` sets items aside for the island, and the build has not opted in to WebAssembly: set `wasm = true`

pub fn decode(byte: u8) -> u32 {
    u32::from(byte)
}
