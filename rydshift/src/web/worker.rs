//! Workers, gloo-worker style: a function of the program run in a worker of its own, with typed
//! messages both ways.
//!
//! A worker shares no memory with the page that spawned it: it runs its own copy of the
//! program, and each message is a copy of a value, written as the bytes of its Rust type and read
//! back on the other side. A message is a value that has a copy: scalars, text, the standard
//! library's collections, cells and values, and the structs and enums of any crate made of those.
//! A shared pointer, a raw pointer, a `&mut`, a closure, or anything else that is a place in the
//! sender's memory has none.

use crate::web::events::EventListener;
use crate::web::sys::MessageEvent;

pub use sides::{Worker, WorkerScope};

/// The sides of a worker and their bindings, in a module of their own: outside it, no value of
/// one is known to be impossible to make, as no value of a handle of `sys` is.
mod sides {
    use std::marker::PhantomData;

    use crate::web::host::{Absent, Handle, JsError};
    use crate::web::sys::{EventTarget, Global, MessageEvent};

    /// A worker the program spawned to run one of its functions: it is sent `In` and sends `Out`.
    #[cfg_attr(rydshift, rydshift_tool::web(worker))]
    pub struct Worker<In, Out> {
        absent: Absent,
        messages: PhantomData<(In, Out)>,
    }

    /// What a worker's function is handed: the worker's side of it, which is sent `In` and sends
    /// `Out`.
    #[cfg_attr(rydshift, rydshift_tool::web(worker_scope))]
    pub struct WorkerScope<In, Out> {
        absent: Absent,
        messages: PhantomData<(In, Out)>,
    }

    impl<In, Out> Clone for Worker<In, Out> {
        #[cfg_attr(rydshift, rydshift_tool::web(identity))]
        fn clone(&self) -> Self {
            match self.absent {}
        }
    }

    impl<In, Out> Clone for WorkerScope<In, Out> {
        #[cfg_attr(rydshift, rydshift_tool::web(identity))]
        fn clone(&self) -> Self {
            match self.absent {}
        }
    }

    impl<In: 'static, Out: 'static> Worker<In, Out> {
        /// Runs `entry` in a worker of its own. The build writes a worker module beside the
        /// spawning module for every named function this value can hold.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "spawn_worker", throws))]
        pub fn spawn(
            scope: &Global,
            entry: fn(WorkerScope<In, Out>),
        ) -> Result<Worker<In, Out>, JsError> {
            let _ = entry;
            scope.as_value().absent()
        }

        /// Sends the worker a copy of `message`.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "post_message"))]
        pub fn post(&self, message: &In) {
            let _ = message;
            match self.absent {}
        }

        /// Stops the worker at once, whatever it is doing.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "terminate_worker"))]
        pub fn terminate(self) {
            match self.absent {}
        }

        /// The message an event of the worker's carries.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "receive_message"))]
        pub(super) fn receive(&self, event: &MessageEvent) -> Out {
            let _ = event;
            match self.absent {}
        }

        /// The platform's worker, which its messages are dispatched at.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "message_port"))]
        pub(super) fn port(&self) -> EventTarget {
            match self.absent {}
        }
    }

    impl<In: 'static, Out: 'static> WorkerScope<In, Out> {
        /// Sends the page that spawned the worker a copy of `message`.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "post_message"))]
        pub fn post(&self, message: &Out) {
            let _ = message;
            match self.absent {}
        }

        /// The worker's global scope, which timers, `fetch` and the rest run in.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "message_port"))]
        pub fn global(&self) -> Global {
            match self.absent {}
        }

        /// The message an event of the page's carries.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "receive_message"))]
        pub(super) fn receive(&self, event: &MessageEvent) -> In {
            let _ = event;
            match self.absent {}
        }

        /// The worker's global, which the page's messages are dispatched at.
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "message_port"))]
        pub(super) fn port(&self) -> EventTarget {
            match self.absent {}
        }
    }
}

impl<In: 'static, Out: 'static> Worker<In, Out> {
    /// Calls `callback` with each message the worker sends, until the listener is dropped.
    pub fn on_message(&self, mut callback: impl FnMut(Out) + 'static) -> EventListener {
        let worker = self.clone();
        EventListener::typed(&self.port(), "message", move |event: MessageEvent| {
            callback(worker.receive(&event));
        })
    }
}

impl<In: 'static, Out: 'static> WorkerScope<In, Out> {
    /// Calls `callback` with each message the page sends, until the listener is dropped.
    pub fn on_message(&self, mut callback: impl FnMut(In) + 'static) -> EventListener {
        let scope = self.clone();
        EventListener::typed(&self.port(), "message", move |event: MessageEvent| {
            callback(scope.receive(&event));
        })
    }
}
