//! Timers on the main run loop: a timer is cancelled when its guard is dropped, which drops the
//! closure. `RydshiftApple`'s `TimerTarget` is what the timer calls.

use crate::apple::host::MainThread;
use target::TimerTarget;

/// The binding, in a module of its own: where its field is not seen, rustc does not take a value
/// of it for one that cannot exist, and the code after one for unreachable.
mod target {
    use std::marker::PhantomData;

    use crate::apple::host::{Absent, MainThread};

    /// What a timer calls: `RydshiftApple`'s object over the closure.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(class = "RydshiftApple.TimerTarget", main_actor)
    )]
    pub(super) struct TimerTarget {
        absent: Absent,
        local: PhantomData<*const ()>,
    }

    impl TimerTarget {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", callback = "main"))]
        pub(super) fn once(main: MainThread, action: Box<dyn FnOnce()>) -> TimerTarget {
            let _ = action;
            main.never()
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", callback = "main"))]
        pub(super) fn repeating(main: MainThread, action: Box<dyn FnMut()>) -> TimerTarget {
            let _ = action;
            main.never()
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(method = "once(after:)"))]
        pub(super) fn once_after(&self, seconds: f64) {
            let _ = (seconds, self.local);
            match self.absent {}
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(method = "every(_:)"))]
        pub(super) fn every(&self, seconds: f64) {
            let _ = seconds;
            match self.absent {}
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidate()"))]
        pub(super) fn invalidate(&self) {
            match self.absent {}
        }
    }
}

/// A closure run once after a delay. Dropping the guard cancels it; `forget` lets it run.
pub struct Timeout {
    target: Option<TimerTarget>,
}

impl Timeout {
    /// Runs `callback` once on the main run loop, `seconds` from now.
    pub fn new(main: MainThread, seconds: f64, callback: Box<dyn FnOnce()>) -> Timeout {
        let target = TimerTarget::once(main, callback);
        target.once_after(seconds);
        Timeout {
            target: Some(target),
        }
    }

    /// Lets the timer run whatever happens to the guard.
    pub fn forget(mut self) {
        self.target = None;
    }
}

impl Drop for Timeout {
    fn drop(&mut self) {
        if let Some(target) = self.target.take() {
            target.invalidate();
        }
    }
}

/// A closure run every interval. Dropping the guard stops it; `forget` keeps it running.
pub struct Interval {
    target: Option<TimerTarget>,
}

impl Interval {
    /// Runs `callback` on the main run loop every `seconds`, the first time `seconds` from now.
    pub fn new(main: MainThread, seconds: f64, callback: Box<dyn FnMut()>) -> Interval {
        let target = TimerTarget::repeating(main, callback);
        target.every(seconds);
        Interval {
            target: Some(target),
        }
    }

    /// Keeps the timer running whatever happens to the guard.
    pub fn forget(mut self) {
        self.target = None;
    }
}

impl Drop for Interval {
    fn drop(&mut self) {
        if let Some(target) = self.target.take() {
            target.invalidate();
        }
    }
}
