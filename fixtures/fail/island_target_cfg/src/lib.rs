//@ backend: typescript
// An island function in a module the island's target leaves out has no export to call: the
// island is the crate compiled for that target, and there the function does not exist.
//~? ERROR rydshift: the island of `island_target_cfg` has no export `

#[cfg(not(target_arch = "wasm32"))]
pub mod native;
