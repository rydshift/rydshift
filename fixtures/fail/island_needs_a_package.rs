//@ flags: --wasm
// An island is compiled by cargo, with a standard library built for its target, so a file
// compiled alone has none.
//~? ERROR rydshift: `island_needs_a_package` has functions that need an island, which is built for a package: use `rydshift build`

pub fn width() -> u32 {
    std::mem::size_of::<u64>() as u32
}
