//@ backend: typescript
//@ flags: --islands
// A function the crate declares and nothing defines is asked of the island's host, which has
// only what its runtime gives: the island is refused where the function is declared.

unsafe extern "C" {
    fn rydshift_nowhere(value: i32) -> i32;
    //~^ ERROR rydshift: the island of `island_absent_symbol` takes `rydshift_nowhere` from `env`, which its host does not provide
}

pub fn call_nowhere(value: i32) -> i32 {
    // SAFETY: the function takes and gives a number.
    unsafe { rydshift_nowhere(value) }
}
