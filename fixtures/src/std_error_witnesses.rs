//! Thread-local and channel errors use their standard sourceless `Error` witnesses.

use std::error::Error;
use std::sync::mpsc::{RecvError, RecvTimeoutError, SendError, TryRecvError, TrySendError};

fn source_is_none<Value: Error>(error: Option<Value>) -> bool {
    match error {
        Some(error) => error.source().is_none(),
        None => true,
    }
}

pub fn main() {
    println!(
        "{} {} {} {} {} {}",
        source_is_none(None::<std::thread::AccessError>),
        source_is_none(None::<SendError<u8>>),
        source_is_none(None::<TrySendError<u8>>),
        source_is_none(None::<RecvError>),
        source_is_none(None::<TryRecvError>),
        source_is_none(None::<RecvTimeoutError>),
    );
}
