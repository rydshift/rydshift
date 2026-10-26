//@ backend: typescript
use std::arch::x86_64::{__m128i, _mm_add_epi32, _mm_set1_epi32};

pub fn doubled(value: i32) -> __m128i {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (SIMD vectors and intrinsics)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    // SAFETY: SSE2 is part of the x86_64 baseline.
    unsafe {
        let lanes = _mm_set1_epi32(value);
        _mm_add_epi32(lanes, lanes)
    }
}
