//! Running futures on the platform's event loop.

use std::future::Future;

use crate::web::sys::Global;

/// Runs `future` to its end on `scope`'s event loop: it is polled whenever it is woken, and
/// dropped once it is ready.
#[cfg_attr(rydshift, rydshift_tool::web(runtime = "spawn"))]
pub fn spawn_local<F: Future<Output = ()> + 'static>(scope: &Global, future: F) {
    // Without a browser there is no scope to run it on, and no call of this.
    let _ = (scope, future);
}
