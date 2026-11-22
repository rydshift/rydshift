//! A worker spawned by the impl that proves a bound of an associated type generic over a parameter
//! of its own, whose messages that parameter chooses: each use of the bound hands the codec of
//! what it gives the parameter. And one whose messages are a projection of a parameter of the
//! impl's, which no trait argument names, at that parameter: the impl's record looks its codec up
//! in the program's table by the identities of both.

use std::marker::PhantomData;

use rydshift::web::Error;
use rydshift::web::sys::Global;
use rydshift::web::worker::{Worker, WorkerScope};

/// Runs in the worker, which it is handed messages of a type its caller chooses.
fn run<Message>(scope: WorkerScope<Message, u8>) {
    let _ = scope;
}

pub trait Started {
    fn start(&self, scope: &Global) -> Result<(), Error>;
}

pub struct Starter<Message>(PhantomData<Message>);

impl<Message: 'static> Started for Starter<Message> {
    fn start(&self, scope: &Global) -> Result<(), Error> {
        Worker::spawn(scope, run::<Message>)?;
        Ok(())
    }
}

pub trait Starting {
    type Start<Message>: Started
    where
        Message: 'static;

    fn starter<Message: 'static>(&self) -> Self::Start<Message>;
}

pub struct Starters;

impl Starting for Starters {
    type Start<Message>
        = Starter<Message>
    where
        Message: 'static;

    fn starter<Message: 'static>(&self) -> Starter<Message> {
        Starter(PhantomData)
    }
}

fn started<Starts: Starting>(starting: &Starts, scope: &Global) -> Result<(), Error> {
    starting.starter::<String>().start(scope)?;
    starting.starter::<Vec<u16>>().start(scope)
}

pub trait Shaped {
    type Out<Item: 'static>: 'static;
}

pub struct Same;

impl Shaped for Same {
    type Out<Item: 'static> = Item;
}

pub struct Shaping<Shape>(PhantomData<Shape>);

impl<Shape: Shaped> Starting for Shaping<Shape> {
    type Start<Message>
        = Starter<<Shape as Shaped>::Out<Message>>
    where
        Message: 'static;

    fn starter<Message: 'static>(&self) -> Starter<<Shape as Shaped>::Out<Message>> {
        Starter(PhantomData)
    }
}

/// Starts a worker of each message through the bound, of each impl.
pub fn start_each(scope: &Global) -> Result<(), Error> {
    started(&Starters, scope)?;
    started(&Shaping::<Same>(PhantomData), scope)
}
