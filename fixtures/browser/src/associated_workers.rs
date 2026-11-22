//! A worker spawned by the impl that proves a bound of an associated type generic over a parameter
//! of its own, whose messages that parameter chooses: each use of the bound hands the codec of
//! what it gives the parameter.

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

/// Starts a worker of each message through the bound.
pub fn start_each(scope: &Global) -> Result<(), Error> {
    started(&Starters, scope)
}
