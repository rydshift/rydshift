//@ backend: typescript
// An island function in a module the island's processor leaves out has no export to call: the
// island is the crate compiled for the system it was analysed for and for WebAssembly's
// instructions, and there the function does not exist.
//~? ERROR rydshift: the island of `island_target_cfg` has no export `

#[cfg(not(target_arch = "wasm64"))]
pub mod native;
