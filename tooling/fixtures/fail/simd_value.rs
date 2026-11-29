//@ backend: typescript
use std::arch::x86_64::__m128i;

pub fn pass(lanes: __m128i) -> __m128i {
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (SIMD vectors and intrinsics)
    //~^^ HELP set `islands = true` in rydshift.toml, or pass `--islands`
    lanes
}
