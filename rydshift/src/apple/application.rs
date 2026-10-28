//! A UIKit app run from Rust: `run` starts the app with `RydshiftApple`'s application delegate,
//! and a closure makes the window of each scene that connects, which its scene delegate keeps.

use crate::apple::host::MainThread;
use crate::apple::uikit::{UiWindow, UiWindowScene};

/// Runs the app, which UIKit ends: `connect` makes the window of each scene that connects, on the
/// main thread.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        function = "RydshiftApple.runApplication(_:)",
        main_actor,
        callback = "main"
    )
)]
pub fn run(main: MainThread, connect: Box<dyn FnMut(UiWindowScene) -> UiWindow>) {
    let _ = connect;
    main.never()
}
