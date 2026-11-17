//! A worker declared by the program's own bindings, whose messages need not outlive the program:
//! an iterator's own `fold` sends what it folds into, which a call of the program's hands the
//! codec of and one of the standard library's own, `count`'s, holds as a handle.

/// The platform's types the iterator spawns its worker through, declared as a binding is.
pub mod platform {
    use std::marker::PhantomData;

    pub enum Absent {}

    #[cfg_attr(rydshift, rydshift_tool::web(interface = "Global"))]
    pub struct Global {
        absent: Absent,
    }

    #[cfg_attr(rydshift, rydshift_tool::web(value))]
    pub struct JsError {
        absent: Absent,
    }

    #[cfg_attr(rydshift, rydshift_tool::web(worker))]
    pub struct Worker<In, Out> {
        absent: Absent,
        messages: PhantomData<(In, Out)>,
    }

    #[cfg_attr(rydshift, rydshift_tool::web(worker_scope))]
    pub struct WorkerScope<In, Out> {
        absent: Absent,
        messages: PhantomData<(In, Out)>,
    }

    impl<In, Out> Worker<In, Out> {
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "spawn_worker", throws))]
        pub fn spawn(
            scope: &Global,
            entry: fn(WorkerScope<In, Out>),
        ) -> Result<Worker<In, Out>, JsError> {
            let _ = entry;
            match scope.absent {}
        }

        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "post_message"))]
        pub fn post(&self, message: &In) {
            let _ = message;
            match self.absent {}
        }
    }

    impl Clone for JsError {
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
}

use platform::{Global, Worker, WorkerScope};

/// Counts down from `left`, its own `fold` sending what it folded into to a worker.
pub struct Counted<'scope> {
    pub scope: &'scope Global,
    pub left: u8,
}

impl Iterator for Counted<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let next = self.left.checked_sub(1)?;
        self.left = next;
        Some(next)
    }

    fn fold<Folded, Step>(mut self, init: Folded, mut step: Step) -> Folded
    where
        Step: FnMut(Folded, u8) -> Folded,
    {
        let mut accumulated = init;
        while let Some(item) = self.next() {
            accumulated = step(accumulated, item);
        }
        if let Ok(worker) = Worker::spawn(self.scope, held::<Folded>) {
            worker.post(&accumulated);
        }
        accumulated
    }
}

/// Runs in the worker, which holds what it is sent.
fn held<Message>(scope: WorkerScope<Message, u8>) {
    let _ = scope;
}

/// Folds the iterator by the program's call, then by the standard library's own `count`, which
/// folds through the iterator's own `fold`.
pub fn folds_through(scope: &Global) -> usize {
    let summed = Counted { scope, left: 3 }
        .fold(0_u32, |total, item| total.saturating_add(u32::from(item)));
    let counted = Counted { scope, left: 4 }.count();
    usize::try_from(summed).unwrap_or(0).saturating_add(counted)
}
