//@ backend: typescript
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

fn held<Message>(scope: WorkerScope<Message, u8>) {
    let _ = scope;
}

// A standard trait's method of the program's impl that keys a function value by a type parameter
// of its own: the standard library's own calls of the method, as `count`'s of `fold`, hand no
// layout of it.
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
    //~^ ERROR rydshift: a standard trait's method of the program's impl keys a value by `Folded`, of its own type parameters, whose layout the standard library's own calls of the method hand none of
    //~^^ ERROR rydshift: a standard trait's method of the program's impl keys a value by `Step`, of its own type parameters, whose layout the standard library's own calls of the method hand none of
    where
        Step: FnMut(Folded, u8) -> Folded,
    {
        let mut accumulated = init;
        while let Some(item) = self.next() {
            accumulated = step(accumulated, item);
        }
        let _ = Worker::spawn(self.scope, held::<Folded>);
        accumulated
    }
}

pub fn counted(scope: &Global) -> usize {
    Counted { scope, left: 3 }.count()
}

// The same of a hasher, which the standard library's own hashing chooses.
pub struct Keyed<'scope> {
    pub scope: &'scope Global,
    pub key: u8,
}

impl std::hash::Hash for Keyed<'_> {
    fn hash<Hashing: std::hash::Hasher>(&self, state: &mut Hashing) {
    //~^ ERROR rydshift: a standard trait's method of the program's impl keys a value by `Hashing`, of its own type parameters, whose layout the standard library's own calls of the method hand none of
        let _ = Worker::spawn(self.scope, held::<Hashing>);
        state.write_u8(self.key);
    }
}

pub fn keyed(scope: &Global) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&Keyed { scope, key: 1 }, &mut hasher);
    std::hash::Hasher::finish(&hasher)
}

// The impl that proves a bound of an associated type generic over a parameter of its own spawns
// a worker whose messages are a projection of a parameter of the impl's, which no trait argument
// names, at that own parameter: the impl's record knows the one and a use of the bound the other,
// and neither knows the type whole.
pub trait Shaped {
    type Out<Item>;
}

pub struct Same;

impl Shaped for Same {
    type Out<Item> = Item;
}

pub trait Started {
    fn start(&self, scope: &Global);
}

pub struct Starter<Message>(std::marker::PhantomData<Message>);

impl<Message> Started for Starter<Message> {
    fn start(&self, scope: &Global) {
        let _ = Worker::spawn(scope, held::<Message>);
    }
}

pub trait Starting {
    type Start<Message>: Started;
    //~^ ERROR rydshift: the impl that proves this bound of an associated type generic over parameters of its own needs the layout of `<Shape as Shaped>::Out<Message>`, built of those parameters and of the impl's own, which neither the impl's record nor a use of the bound knows whole
    //~^^ ERROR rydshift: the impl that proves this bound of an associated type generic over parameters of its own needs the codec of `<Shape as Shaped>::Out<Message>`, built of those parameters and of the impl's own, which neither the impl's record nor a use of the bound knows whole

    fn starter<Message>(&self) -> Self::Start<Message>;
}

pub struct Shaping<Shape>(std::marker::PhantomData<Shape>);

impl<Shape: Shaped> Starting for Shaping<Shape> {
    type Start<Message> = Starter<<Shape as Shaped>::Out<Message>>;

    fn starter<Message>(&self) -> Starter<<Shape as Shaped>::Out<Message>> {
        Starter(std::marker::PhantomData)
    }
}

pub fn started<Starts: Starting>(starting: &Starts, scope: &Global) {
    starting.starter::<u8>().start(scope);
}

pub fn shaped(scope: &Global) {
    started(&Shaping::<Same>(std::marker::PhantomData), scope);
}
