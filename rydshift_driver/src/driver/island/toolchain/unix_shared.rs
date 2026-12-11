//! What WASI shares of unix's in an island's standard library, by the paths a program analysed
//! for a unix host names it: the operating system's text as bytes, the raw descriptors, which
//! WASI's standard library compiles from unix's own sources, and unix's extensions of processes,
//! which the island's host starts (`process.rs`).

use std::path::Path;

use super::host_errors::{read, replaced, under, write};

/// Where the platforms' modules are declared.
const OS: [&str; 4] = ["std", "src", "os", "mod.rs"];

/// The declaration of WASI's module, and what it becomes: it and the modules of unix's it shares.
pub(super) const SHARED: (&str, &str) = (
    "        #[cfg(any(target_env = \"p1\", target_env = \"p2\", target_env = \"p3\"))]\n        pub mod wasi;\n",
    "        #[cfg(any(target_env = \"p1\", target_env = \"p2\", target_env = \"p3\"))]\n        pub mod wasi;\n        #[cfg(any(target_env = \"p1\", target_env = \"p2\", target_env = \"p3\"))]\n        #[stable(feature = \"rust1\", since = \"1.0.0\")]\n        pub mod unix {\n            #[stable(feature = \"rust1\", since = \"1.0.0\")]\n            pub mod ffi {\n                #[stable(feature = \"rust1\", since = \"1.0.0\")]\n                pub use crate::os::wasi::ffi::{OsStrExt, OsStringExt};\n            }\n            #[stable(feature = \"rust1\", since = \"1.0.0\")]\n            pub mod io {\n                #[stable(feature = \"rust1\", since = \"1.0.0\")]\n                pub use crate::os::fd::*;\n            }\n            pub mod process;\n            #[stable(feature = \"rust1\", since = \"1.0.0\")]\n            pub mod prelude {\n                #[stable(feature = \"rust1\", since = \"1.0.0\")]\n                pub use super::ffi::{OsStrExt, OsStringExt};\n                #[stable(feature = \"rust1\", since = \"1.0.0\")]\n                pub use super::io::{AsFd, AsRawFd, BorrowedFd, FromRawFd, IntoRawFd, OwnedFd, RawFd};\n                #[stable(feature = \"rust1\", since = \"1.0.0\")]\n                pub use super::process::{CommandExt, ExitStatusExt};\n            }\n        }\n",
);

/// Declares the modules of unix's WASI shares in the island's standard library under `library`.
pub(super) fn shared(library: &Path) -> Result<(), String> {
    let file = under(library, &OS);
    write(&file, &replaced(&read(&file)?, SHARED)?)
}
