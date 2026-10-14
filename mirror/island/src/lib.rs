//! What a crate with islands stands on. Neither module is used as a dependency: the source of
//! each is injected into the crate an island is compiled from. Here they are modules so that
//! they are compiled and tested on their own. A formatter is made from the options the host
//! hands over, which the standard library offers only with a feature: the compiler turns it on
//! for every island.

#![feature(formatting_options)]

pub mod support;
pub mod wire;

#[cfg(test)]
mod tests;
