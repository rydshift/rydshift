//! The parity suite's cases of constants generic code computes, which only a crate that turns on
//! `generic_const_exprs` writes: the feature holds the whole crate to the trait solver it needs.

#![feature(generic_const_exprs)]
#![expect(incomplete_features, reason = "computed constants are the case")]

pub mod computed_constants;
pub mod computed_elsewhere;
