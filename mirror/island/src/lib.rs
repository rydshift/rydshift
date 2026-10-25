//! What a crate with islands stands on. Neither module is used as a dependency: the source of
//! each is injected into the crate an island is compiled from, and `source` is that text. Here
//! they are modules so that they are compiled and tested on their own. A formatter is made from
//! the options the host hands over, which the standard library offers only with a feature: the
//! compiler turns it on for every island. The compiler reads only `source`, so it does not take
//! `compiled` and builds on a stable toolchain.

#![cfg_attr(feature = "compiled", feature(formatting_options))]

pub mod source;
#[cfg(feature = "compiled")]
pub mod support;
#[cfg(feature = "compiled")]
pub mod wire;

#[cfg(all(test, feature = "compiled"))]
mod tests;
