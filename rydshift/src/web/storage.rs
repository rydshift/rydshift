//! The window's storage, by key, as text.

use crate::web::sys::{SecurityError, Storage, Window};

/// `localStorage`: what the origin keeps across visits. An origin the platform keeps nothing
/// for, an opaque one, has none.
pub fn local(window: &Window) -> Result<Storage, SecurityError> {
    window.local_storage()
}

/// `sessionStorage`: what the origin keeps for as long as the tab is open.
pub fn session(window: &Window) -> Result<Storage, SecurityError> {
    window.session_storage()
}
