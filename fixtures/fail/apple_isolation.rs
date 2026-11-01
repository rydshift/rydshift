//@ backend: swift
// What no isolation of Swift's compiles: a static made by code of the main actor, which Swift
// makes on whichever thread first reads it, and a value bound to the main thread made `Send`,
// which would let another thread hold it.

use bindings::{MainThread, Undo};

/// The bindings, in a module of their own: where their fields are not seen, rustc does not take a
/// value of them for one that cannot exist, and the code after one for unreachable.
mod bindings {
    use std::marker::PhantomData;

    pub enum Absent {}

    #[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
    pub struct MainThread {
        absent: Absent,
        local: PhantomData<*const ()>,
    }

    impl MainThread {
        #[cfg_attr(rydshift, rydshift_tool::apple(detect_main_thread))]
        pub fn detect() -> Option<MainThread> {
            None
        }
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UndoManager", main_actor))]
    pub struct Undo {
        absent: Absent,
        local: PhantomData<*const ()>,
    }

    impl Undo {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
        pub fn new(main: MainThread) -> Undo {
            let _ = main.local;
            match main.absent {}
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(property = "canUndo"))]
        pub fn can_undo(&self) -> bool {
            let _ = self.local;
            match self.absent {}
        }
    }
}

/// Code of the main actor's, as it calls a binding of the main actor's.
pub fn undoes() -> u32 {
    match MainThread::detect() {
        Some(main) => u32::from(Undo::new(main).can_undo()),
        None => 0,
    }
}

pub static UNDOES: fn() -> u32 = undoes;
//~^ ERROR rydshift: the Swift back end does not translate a static, or a constant made once, whose value code of the main actor makes, as Swift makes it on whichever thread first reads it

/// A value bound to the main thread, by the proof it holds.
pub struct Proven(pub MainThread);

unsafe impl Send for Proven {}
//~^ ERROR rydshift: the Swift back end does not translate `Send` or `Sync` of a value bound to the main thread, which Swift touches only there
