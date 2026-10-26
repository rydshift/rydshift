//@ backend: typescript
//@ flags: --islands
// Assembly written for the machine the crate is analysed on is compiled into an island like
// the rest of the function, and the island is not that machine: rustc says so where it is.
//~? ERROR rydshift: the build of the island of `island_native_asm` failed

pub fn pause() -> u32 {
    // SAFETY: `pause` reads and writes nothing.
    unsafe { core::arch::asm!("pause") }
    //~^ ERROR inline assembly is not stable yet on this architecture
    1
}
