// A worker runs a public function of the crate that spawns it, named where it is spawned, and its
// messages cross as bytes: the module written for the worker imports the function, and a
// message is a copy written by the codec of its type.

use std::collections::HashMap;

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
        pub fn spawn(scope: &Global, entry: fn(WorkerScope<In, Out>)) -> Result<Worker<In, Out>, JsError> {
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

pub fn run(scope: WorkerScope<u8, u8>) {
    let _ = scope;
}

pub fn run_map(scope: WorkerScope<HashMap<String, u8>, u8>) {
    let _ = scope;
}

fn hidden(scope: WorkerScope<u8, u8>) {
    let _ = scope;
}

pub fn untyped(byte: u8) {
    let _ = byte;
}

pub fn named_elsewhere(scope: &Global) {
    let entry: fn(WorkerScope<u8, u8>) = run;
    let _ = Worker::spawn(scope, entry);
    //~^ ERROR rydshift: a worker runs a function of the crate, named where the worker is spawned
}

pub fn of_another_crate(scope: &Global) {
    let _ = Worker::<u8, u8>::spawn(scope, std::mem::drop);
    //~^ ERROR rydshift: a worker runs a function of the crate that spawns it
}

pub fn private(scope: &Global) {
    let _ = Worker::spawn(scope, hidden);
    //~^ ERROR rydshift: `hidden` runs in a worker, whose module imports it: it is public
}

pub fn uncopied(scope: &Global) {
    let _ = Worker::spawn(scope, run_map);
    //~^ ERROR rydshift: a worker's messages cross as bytes, and `std::collections::HashMap<std::string::String, u8>` has none
}
