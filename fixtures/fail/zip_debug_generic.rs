// A `Zip`'s `Debug` writes its iterators unless both are `TrustedRandomAccessNoCoerce`, which
// Rust's specialization decides of the concrete types: generic code is not told.

use std::fmt::Debug;
use std::iter::Zip;

pub fn written<A: Iterator + Debug, B: Iterator + Debug>(zipped: &Zip<A, B>) -> String {
    format!("{zipped:?}")
    //~^ ERROR rydshift: a `Zip`'s `Debug` writes its iterators unless both are `TrustedRandomAccessNoCoerce`, which generic code is not told
}
