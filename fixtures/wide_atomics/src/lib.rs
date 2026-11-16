//! Parity fixtures for atomics of 128 bits and atomics over a type parameter. TypeScript sets
//! the functions that start threads aside in an island. Each `pub mod` is a fixture module, as
//! in `fixtures`.

#![feature(generic_atomic, atomic_internals)]
#![cfg_attr(target_has_atomic = "128", feature(integer_atomics))]
#![expect(
    internal_features,
    reason = "`AtomicPrimitive`, the bound an atomic of a type parameter needs, is behind `atomic_internals`"
)]

pub mod wide_atomics;
