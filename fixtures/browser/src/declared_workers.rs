//! A worker declared by the program's own bindings, whose messages need not outlive the program:
//! an iterator's own `fold` sends what it folds into, which a call of the program's hands the
//! codec of and one of the standard library's own, `count`'s, holds as a handle; and an impl's
//! method sends a type of its impl's parameter and its own both, whose codec it looks up; and a
//! key's own `hash` sends the hasher it is hashed into.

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

/// Runs in the worker, which holds what it is sent.
fn held<Message>(scope: WorkerScope<Message, u8>) {
    let _ = scope;
}

/// A family of types, one for each type it is applied to.
pub trait Family {
    type Member<Item: 'static>: 'static;
}

/// The family of boxes.
pub struct Boxes;

impl Family for Boxes {
    type Member<Item: 'static> = Box<Item>;
}

/// What spawns a worker for a type its method chooses.
pub trait Sends {
    fn send<Own: 'static>(&self, scope: &Global);
}

/// What holds a family, whose member of the method's own type its worker is sent: a type of the
/// impl's parameter and the method's own both, which the program's table holds the codec of.
pub struct Holder<Held>(pub std::marker::PhantomData<Held>);

impl<Held: Family> Sends for Holder<Held> {
    fn send<Own: 'static>(&self, scope: &Global) {
        let _ = Worker::spawn(scope, held::<Held::Member<Own>>);
    }
}

/// Spawns a worker for the family of boxes' member of bytes.
pub fn families_through(scope: &Global) {
    Holder::<Boxes>(std::marker::PhantomData).send::<u8>(scope);
}

/// Spawns a worker whose messages are of the type a generic caller hands it.
pub fn spawning_for<Value: 'static>(scope: &Global, _value: Value) {
    let _ = Worker::spawn(scope, held::<Value>);
}

/// Hands on a closure written in generic code, which reaches a worker's message only as the type
/// another generic function spawns for.
pub fn closing_over<Captured: Copy + 'static>(scope: &Global, captured: Captured) {
    spawning_for(scope, move || captured);
}

/// Closes over a byte, through generic code that spawns a worker for the closure's type.
pub fn closed_through(scope: &Global) {
    closing_over(scope, 7_u8);
}

/// A closure behind an opaque return, which a caller outside this function names only as that.
fn offsetting(offset: u8) -> impl Fn(u8) -> u8 + 'static {
    move |value| value.saturating_add(offset)
}

/// Spawns a worker for the type of a closure an opaque return names.
pub fn opaque_through(scope: &Global) {
    spawning_for(scope, offsetting(3));
}
