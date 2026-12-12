//! A crate whose types another crate re-exports and holds, as toml_datetime's are toml's: a
//! crate that reaches them through that crate alone names them by its path.

mod stamp;

pub use stamp::{Mark, Stamp, Zone};
