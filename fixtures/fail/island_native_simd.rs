//@ backend: typescript
//@ flags: --islands
// The intrinsics of the machine the crate is analysed on do not exist where an island runs:
// rustc says so where they are named.
//~? ERROR rydshift: the build of the island of `island_native_simd` failed

use std::arch::x86_64::{_mm_add_epi32, _mm_cvtsi128_si32, _mm_set1_epi32};
//~^ ERROR unresolved import `std::arch::x86_64`

pub fn doubled(value: i32) -> i32 {
    // SAFETY: SSE2 is part of the x86_64 baseline.
    unsafe {
        let lanes = _mm_set1_epi32(value);
        _mm_cvtsi128_si32(_mm_add_epi32(lanes, lanes))
    }
}
