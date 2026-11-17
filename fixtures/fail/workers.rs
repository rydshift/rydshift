// A worker runs a function of the crate, whose module is written beside the place it becomes a
// function value and registered for that value, and its messages cross as bytes: a message is a
// copy written by the codec of its type, which a place in the sending side's memory has none of.

// The platform's types, in a module of their own: outside it no value of one is known to be
// impossible to make, as outside the crate that declares them.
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
    }

    impl Clone for JsError {
        #[cfg_attr(rydshift, rydshift_tool::web(identity))]
        fn clone(&self) -> Self {
            match self.absent {}
        }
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

    impl Global {
        #[cfg_attr(rydshift, rydshift_tool::web(runtime = "spawn_worker"))]
        pub fn spawn_untyped(&self, entry: fn(u8)) -> u8 {
            let _ = entry;
            match self.absent {}
        }
    }

    // Spawned here, where the binding is declared: no module of the program translates whole.
    pub fn without_messages(scope: &Global) {
        let _ = scope.spawn_untyped(super::untyped);
        //~^ ERROR rydshift: a worker without the types of its messages
    }
}

use platform::{Global, Worker, WorkerScope};

// A shared pointer's copy would share nothing with what it points at.
pub fn shared(scope: &Global) {
    let _ = Worker::spawn(scope, run_shared);
    //~^ ERROR rydshift: a worker's messages cross as copies, and `std::rc::Rc<u8>` is a place in the memory of the side that sends it, which the other side has no copy of
}

// Nor would a raw pointer's, inside whatever holds it.
pub fn pointing(scope: &Global) {
    let _ = Worker::spawn(scope, run_pointing);
    //~^ ERROR rydshift: a worker's messages cross as copies, and `*const u8` is a place in the memory of the side that sends it, which the other side has no copy of
}

pub fn run(scope: WorkerScope<u8, u8>) {
    let _ = scope;
}

pub fn untyped(byte: u8) {
    let _ = byte;
}

pub fn run_shared(scope: WorkerScope<std::rc::Rc<u8>, u8>) {
    let _ = scope;
}

pub struct Pointing {
    pub at: *const u8,
    //~^ ERROR rydshift: Rust code too complex to compile without wasm (raw pointers): opt in to wasm, or simplify the code or its dependencies
}

pub fn run_pointing(scope: WorkerScope<Pointing, u8>) {
    let _ = scope;
}

// A drain takes its elements out of a vector it borrows mutably, which its drop changes.
pub fn draining(scope: &Global) {
    let _ = Worker::spawn(scope, run_draining);
    //~^ ERROR rydshift: a worker's messages cross as copies, and `std::vec::Drain<'_, u8>` is a place in the memory of the side that sends it, which the other side has no copy of
}

pub fn run_draining(scope: WorkerScope<std::vec::Drain<'static, u8>, u8>) {
    let _ = scope;
}

// A file is a descriptor in the sending side's own table of them.
pub fn reading(scope: &Global) {
    let _ = Worker::spawn(scope, run_reading);
    //~^ ERROR rydshift: a worker's messages cross as copies, and `std::fs::File` is a place in the memory of the side that sends it, which the other side has no copy of
}

pub fn run_reading(scope: WorkerScope<std::fs::File, u8>) {
    let _ = scope;
}

// A standard trait's method of its own type parameters is called by the runtime, which hands it
// no codec of them.
pub struct Counted {
    pub scope: Global,
}

impl Iterator for Counted {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        None
    }

    fn fold<Folded, Step>(self, init: Folded, _step: Step) -> Folded
    //~^ ERROR rydshift: a trait's method spawns a worker, or calls what does, whose messages its type parameters choose, and a trait's record hands its methods no codec of them
    where
        Step: FnMut(Folded, u8) -> Folded,
    {
        let _ = Worker::spawn(&self.scope, run_generic::<Folded>);
        init
    }
}

pub fn run_generic<Message>(scope: WorkerScope<Message, u8>) {
    let _ = scope;
}

// A closure written in generic code that reaches a message only as the type another generic
// function's spawn chooses, which the instances it is registered for are taken before.
pub fn spawning<T: 'static>(scope: &Global, _value: T) {
    let _ = Worker::spawn(scope, run_generic::<T>);
}

pub fn closing<U: Copy + 'static>(scope: &Global, captured: U) {
    spawning(scope, move || captured);
    //~^ ERROR rydshift: a closure written in generic code reaches a worker's message only through a type another generic function chooses, which is known too late to register it
}

pub fn closing_bytes(scope: &Global) {
    closing(scope, 3_u8);
}
