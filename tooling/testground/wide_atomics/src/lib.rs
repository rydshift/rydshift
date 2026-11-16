//! The parity suite's case of atomics of 128 bits and atomics over a type parameter, apart from
//! the islands crate, as its island is compiled for a target with no 128-bit atomics.

#![feature(atomic_internals, generic_atomic)]
#![cfg_attr(target_has_atomic = "128", feature(integer_atomics))]
#![expect(
    internal_features,
    reason = "`AtomicPrimitive`, the bound an atomic of a type parameter needs, is behind `atomic_internals`"
)]

pub mod wide_atomic_ops;
