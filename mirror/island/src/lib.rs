//! What a crate with islands stands on. Neither module is used as a dependency: the source of
//! each is injected into the crate an island is compiled from. Here they are modules so that
//! they are compiled and tested on their own.

pub mod support;
pub mod wire;

#[cfg(test)]
mod tests;
