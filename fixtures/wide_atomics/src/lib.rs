//! Parity fixtures for atomics of 128 bits, which every Apple target has and WebAssembly does
//! not, so only a back end that expresses threads itself builds them. Each `pub mod` is a
//! fixture module, as in `fixtures`.

#![feature(integer_atomics, generic_atomic, atomic_internals)]
#![expect(
    internal_features,
    reason = "`AtomicPrimitive`, the bound an atomic of a type parameter needs, is behind `atomic_internals`"
)]

pub mod wide_atomics;
