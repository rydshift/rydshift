//@ backend: swift
// An impl that conforms to a protocol of Swift's through an adapter, in a build that runs nowhere
// in particular: an adapter is an object of the main actor's.

use std::marker::PhantomData;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
pub struct MainThread {
    pub absent: Absent,
    pub local: PhantomData<*const ()>,
}

#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait WindowDelegate: Sized + 'static {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidResize(_:)"))]
    fn window_did_resize(&self, main: MainThread, size: f64) {
        let _ = size;
        match main.absent {}
    }
}

pub struct Watcher;

impl WindowDelegate for Watcher {
//~^ ERROR rydshift: an adapter runs on the main actor: set `isolation = "main-actor"` in `[translation]`
    fn window_did_resize(&self, main: MainThread, size: f64) {
        let _ = (main, size);
    }
}
