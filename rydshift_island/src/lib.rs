//! What a crate with islands stands on. Neither module is used as a dependency: the source of
//! each is injected into the crate an island is compiled from, and `source` is that text. Here
//! they are modules so that they are compiled and tested on their own. A formatter is made from
//! the options the host hands over, an `io::Error` made as the library makes one, and every kind
//! of one is named, which the standard library offers only with features: the compiler
//! turns them on for every island. The compiler reads only `source`, so it does not take
//! `compiled` and builds on a stable toolchain.

#![cfg_attr(
    feature = "compiled",
    feature(
        formatting_options,
        io_const_error,
        io_error_more,
        io_error_inprogress,
        io_error_too_many_open_files,
        io_error_input_output_error,
        io_error_uncategorized
    )
)]

pub mod source;
#[cfg(feature = "compiled")]
pub mod support;
#[cfg(feature = "compiled")]
pub mod wire;

#[cfg(all(test, feature = "compiled"))]
mod tests;

/// The table of the payloads of `io::Error` that cross as their values, which the root of a
/// crate an island is compiled from holds: here the tests' own.
#[cfg(feature = "compiled")]
#[doc(hidden)]
pub mod __rydshift_payloads {
    #[cfg(not(test))]
    pub static PAYLOADS: &[crate::wire::payload::Payload] = &[];
    #[cfg(test)]
    pub use crate::tests::payloads::PAYLOADS;
}
