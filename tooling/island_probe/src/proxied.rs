//! A generic function the program calls, as the compiler writes its export: a proxy of its type
//! parameter that holds the program's value by its entry and implements the parameter's bound by
//! calling the program's implementation through the host. A panic of the program's unwinds
//! through the island as the program's, and is thrown again once the export returns.

use std::cell::Cell;

use super::{support, wire};

/// What a counter of the program's does.
trait Counter {
    fn count(&self) -> u32;
    fn bump(&mut self, by: u32);
    fn fresh() -> Self;
    fn twin(&self) -> Self;
}

/// Bumps `second` by what `first` counts, lets go of `first`, and gives a twin of a fresh
/// counter.
fn tally<Held: Counter>(first: Held, second: &mut Held) -> Held {
    second.bump(first.count());
    drop(first);
    let made = Held::fresh();
    made.twin()
}

/// Puts what `second` was where `first` is and the other way about, then a fresh counter where
/// `first` is, and gives what that replaced.
fn replace<Held: Counter>(first: &mut Held, second: &mut Held) -> Held {
    std::mem::swap(first, second);
    first.bump(1);
    std::mem::replace(first, Held::fresh())
}

thread_local! {
    /// The entry of the parameter's implementations in the call, which `fresh` is called by.
    static TYPES: Cell<[u64; 1]> = const { Cell::new([0; 1]) };
}

/// Restores the entries of a call around this one as it ends.
struct Types([u64; 1]);

impl Drop for Types {
    fn drop(&mut self) {
        TYPES.set(self.0);
    }
}

/// The proxy of the parameter: a counter of the program's.
struct Proxy(wire::proxy::Held);

impl wire::Encode for Proxy {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), wire::TooLong> {
        wire::Encode::encode(&self.0.entry(), output)
    }
}

impl wire::Give for Proxy {
    fn give(self, output: &mut Vec<u8>) -> Result<(), wire::TooLong> {
        wire::Encode::encode(&self.0.given_entry(), output)
    }
}

impl wire::Decode for Proxy {
    fn decode(input: &mut wire::Input<'_>) -> Result<Self, wire::Malformed> {
        wire::Decode::decode(input).map(|entry| Proxy(wire::proxy::Held::owned(entry)))
    }
}

impl wire::Forget for Proxy {
    fn forget(self) {
        self.0.given_entry();
    }
}

impl wire::proxy::Proxy for Proxy {
    fn entry(&self) -> u64 {
        self.0.entry()
    }

    fn given_entry(&self) -> u64 {
        self.0.given_entry()
    }

    fn moved(&self) -> wire::proxy::Held {
        self.0.moved()
    }

    fn of(held: wire::proxy::Held) -> Self {
        Proxy(held)
    }

    fn types() -> u64 {
        TYPES.get()[0]
    }
}

impl Drop for Proxy {
    fn drop(&mut self) {
        match self.0.release() {
            Ok(()) => {}
            Err(wire::proxy::Called::Panicked { panic, message }) => {
                support::program_panicked(panic, message)
            }
            Err(failure) => support::host_broke(&failure),
        }
    }
}

/// Calls the program's method `method` of the value at `entry` with `input`, and reads what it
/// gives.
fn forwarded<Answer: wire::Decode>(entry: u64, method: u32, input: &[u8]) -> Answer {
    let written = match wire::proxy::Held::call(entry, method, input) {
        Ok(written) => written,
        Err(wire::proxy::Called::Panicked { panic, message }) => {
            support::program_panicked(panic, message)
        }
        Err(failure) => support::host_broke(&failure),
    };
    let mut answer = wire::Input::new(&written);
    let value = match wire::Decode::decode(&mut answer) {
        Ok(value) => value,
        Err(failure) => support::host_broke(&failure),
    };
    if let Err(failure) = answer.finish() {
        support::host_broke(&failure)
    }
    value
}

impl Counter for Proxy {
    fn count(&self) -> u32 {
        forwarded(self.0.entry(), 0, &[])
    }

    fn bump(&mut self, by: u32) {
        let mut input = Vec::new();
        if let Err(failure) = wire::Encode::encode(&by, &mut input) {
            support::host_broke(&failure)
        }
        forwarded::<()>(self.0.entry(), 1, &input);
    }

    fn fresh() -> Self {
        Proxy(wire::proxy::Held::owned(forwarded(TYPES.get()[0], 2, &[])))
    }

    fn twin(&self) -> Self {
        Proxy(wire::proxy::Held::owned(forwarded(self.0.entry(), 3, &[])))
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn probe_proxied_tally() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let types: [u64; 1] = wire::Decode::decode(&mut input)?;
        let _types = Types(TYPES.replace(types));
        let first: u64 = wire::Decode::decode(&mut input)?;
        let second: u64 = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let given = tally(
            Proxy(wire::proxy::Held::owned(first)),
            wire::places::Place::of(Proxy(wire::proxy::Held::owned(second))).lend(),
        );
        wire::Encode::encode(&given.0.given_entry(), output)?;
        Ok(())
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn probe_proxied_replace() {
    support::answered(|input, output| -> Result<(), wire::Fault> {
        let mut input = wire::Input::new(input);
        let types: [u64; 1] = wire::Decode::decode(&mut input)?;
        let _types = Types(TYPES.replace(types));
        let first: u64 = wire::Decode::decode(&mut input)?;
        let second: u64 = wire::Decode::decode(&mut input)?;
        input.finish()?;
        let given = replace(
            wire::places::Place::of(Proxy(wire::proxy::Held::owned(first))).lend(),
            wire::places::Place::of(Proxy(wire::proxy::Held::owned(second))).lend(),
        );
        wire::Encode::encode(&given.0.given_entry(), output)?;
        Ok(())
    });
}
