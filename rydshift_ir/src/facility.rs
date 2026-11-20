//! What the system a back end's output runs on gives a program beyond the language: a facility of
//! the operating system Rust's library calls, which an output may reach or have none of.

use serde::{Deserialize, Serialize};

/// A facility of the system a program runs on.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Facility {
    /// A file's advisory lock, `flock`: `File::lock`, `lock_shared`, their `try_` forms and
    /// `unlock`.
    FileLocks,
}
