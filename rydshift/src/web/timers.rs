//! Timers, gloo-style: a timer is cancelled when its guard is dropped.

use crate::web::Error;
use crate::web::host::JsFunction;
use crate::web::sys::{Global, TimerHandler};

/// A closure run once after a delay. Dropping the guard cancels it; `forget` lets it run.
pub struct Timeout {
    scope: Global,
    id: i32,
    function: Option<JsFunction>,
}

impl Timeout {
    /// Runs `callback` once, `milliseconds` from now, on `scope`'s event loop.
    pub fn new(
        scope: &Global,
        milliseconds: i32,
        callback: impl FnOnce() + 'static,
    ) -> Result<Timeout, Error> {
        let closure: Box<dyn FnOnce()> = Box::new(callback);
        let function = JsFunction::wrap(scope, closure);
        let scheduled =
            scope.set_timeout_with_timeout(TimerHandler::Function(function.clone()), milliseconds);
        let id = match scheduled {
            Ok(id) => id,
            Err(error) => {
                function.revoke();
                return Err(error.into());
            }
        };
        Ok(Timeout {
            scope: scope.clone(),
            id,
            function: Some(function),
        })
    }

    /// Lets the timer run whatever happens to the guard.
    pub fn forget(mut self) {
        self.function = None;
    }
}

impl Drop for Timeout {
    fn drop(&mut self) {
        if let Some(function) = self.function.take() {
            self.scope.clear_timeout_with_id(self.id);
            function.revoke();
        }
    }
}

/// A closure run every interval. Dropping the guard stops it; `forget` keeps it running.
pub struct Interval {
    scope: Global,
    id: i32,
    function: Option<JsFunction>,
}

impl Interval {
    /// Runs `callback` every `milliseconds` on `scope`'s event loop.
    pub fn new(
        scope: &Global,
        milliseconds: i32,
        callback: impl FnMut() + 'static,
    ) -> Result<Interval, Error> {
        let closure: Box<dyn FnMut()> = Box::new(callback);
        let function = JsFunction::wrap(scope, closure);
        let scheduled =
            scope.set_interval_with_timeout(TimerHandler::Function(function.clone()), milliseconds);
        let id = match scheduled {
            Ok(id) => id,
            Err(error) => {
                function.revoke();
                return Err(error.into());
            }
        };
        Ok(Interval {
            scope: scope.clone(),
            id,
            function: Some(function),
        })
    }

    /// Keeps the interval running for as long as the page lives.
    pub fn forget(mut self) {
        self.function = None;
    }
}

impl Drop for Interval {
    fn drop(&mut self) {
        if let Some(function) = self.function.take() {
            self.scope.clear_interval_with_id(self.id);
            function.revoke();
        }
    }
}
