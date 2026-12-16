//! The source of two modules, each with a counter of its own.

use std::sync::atomic::{AtomicU32, Ordering};

static CALLS: AtomicU32 = AtomicU32::new(0);

pub fn counted(by: u32) -> u32 {
    crate::aside::set_aside!();
    CALLS.fetch_add(by, Ordering::SeqCst).wrapping_add(by)
}

pub fn module() -> &'static str {
    crate::aside::set_aside!();
    module_path!()
}

pub mod inner {
    pub fn deeper() -> &'static str {
        crate::aside::set_aside!();
        module_path!()
    }
}
