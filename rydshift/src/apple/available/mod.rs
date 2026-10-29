//! The availability tokens: each proves the platform the program runs on has what came in a version past the runtime's baseline, which a binding of it takes.
//!
//! Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
//! `pixi run generate:apple` writes it again; never edit it.

use crate::apple::host::{Absent, Platform};

include!("since_26_0.rs");
include!("since_ios_26_1.rs");
include!("since_macos_26_0_ios_18_0_catalyst_18_0.rs");
