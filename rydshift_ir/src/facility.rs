//! What the system a back end's output runs on gives a program beyond the language: a facility of
//! the operating system Rust's library calls, which an output may reach or have none of.

use serde::{Deserialize, Serialize};

/// A facility of the system a program runs on.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Facility {
    /// A file's advisory lock, `flock`: `File::lock`, `lock_shared`, their `try_` forms and
    /// `unlock`.
    FileLocks,
    /// What a child is set up with before its program runs: code of the program's run in it, and
    /// its supplementary groups, process group and root directory (`CommandExt`'s `pre_exec`,
    /// `groups`, `process_group` and `chroot`).
    ChildSetup,
}
