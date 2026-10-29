//! What every Apple binding stands on: what no value of the platform's is natively, the proofs
//! a binding takes, and what one that throws gives.

use std::marker::PhantomData;

/// What stands for a value of the platform where there is none: no value of it exists, so a
/// binding's body matches on it and runs nothing.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Absent {}

/// The proof that the program runs on one of Apple's platforms, which a binding that reaches
/// the platform through nothing else takes. A translation always has it.
#[cfg_attr(rydshift, rydshift_tool::apple(platform))]
#[derive(Clone, Copy, Debug)]
pub struct Platform {
    absent: Absent,
}

impl Platform {
    /// The proof, where the program runs on one of Apple's platforms.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_platform))]
    pub fn detect() -> Option<Platform> {
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        match self.absent {}
    }
}

/// The proof that the code holding it runs on the main thread, which a binding of the main actor
/// takes. It stays on the thread that made it.
#[cfg_attr(rydshift, rydshift_tool::apple(main_thread))]
#[derive(Copy, Debug)]
pub struct MainThread {
    absent: Absent,
    /// Keeps the proof on the thread that made it.
    local: PhantomData<*const ()>,
}

/// A copy of the proof is the proof.
impl Clone for MainThread {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        *self
    }
}

impl MainThread {
    /// The proof, where the code runs on the main thread: `Thread.isMainThread`.
    #[cfg_attr(rydshift, rydshift_tool::apple(detect_main_thread))]
    pub fn detect() -> Option<MainThread> {
        None
    }

    /// What a binding that takes the proof gives natively: nothing, since no proof exists.
    pub fn never<T>(self) -> T {
        let _ = self.local;
        match self.absent {}
    }
}

/// What a binding that throws threw: Swift's `any Error`.
#[cfg_attr(rydshift, rydshift_tool::apple(error))]
pub struct Error {
    absent: Absent,
}

impl Error {
    /// What the error says of itself, as Foundation describes it.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedDescription"))]
    pub fn localized_description(&self) -> String {
        match self.absent {}
    }
}
