//@ backend: swift
// A binding of the main actor in a build that runs nowhere in particular: Swift calls it only
// from the main actor, which the build's isolation says the code is not.

use std::marker::PhantomData;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
pub struct MainThread {
    absent: Absent,
    local: PhantomData<*const ()>,
}

#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.UndoManager", main_actor))]
pub struct Undo {
    absent: Absent,
    local: PhantomData<*const ()>,
}

impl Undo {
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> Undo {
    //~^ ERROR rydshift: this binding runs on the main actor: set `isolation = "main-actor"` in `[translation]`
        let _ = main.local;
        match main.absent {}
    }

    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canUndo"))]
    pub fn can_undo(&self) -> bool {
    //~^ ERROR rydshift: this binding runs on the main actor: set `isolation = "main-actor"` in `[translation]`
        let _ = self.local;
        match self.absent {}
    }
}
