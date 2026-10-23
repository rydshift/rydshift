//! What a crate with islands stands on. This file is injected, as it is, into the crate an
//! island is compiled from, so it names nothing but `std` and nothing by its own path.
//!
//! An island function is reached through an export that runs it inside `guarded`. A call
//! either returns, panics or fails, and the host asks which through `outcome` before it
//! trusts what the export gave back.
//!
//! A function whose arguments or answer are more than one value of the machine each is run
//! inside `answered`: the host writes the arguments as bytes where `input` says, and reads
//! the answer from `output`.
//!
//! None of this is exported here. A program's island holds the support of each of its crates
//! that has island functions, so each crate exports what the host reaches of its own under
//! names of its own.

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt::Display;
use std::io::Write;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::Once;

/// What a panic is reported as when its payload is not a string, as Rust's own hook does.
const OPAQUE_PAYLOAD: &str = "Box<dyn Any>";

/// `outcome`: the call returned, and what the export gave back is its value.
pub const RETURNED: u32 = 0;
/// `outcome`: the call panicked. The message is the panic's.
pub const PANICKED: u32 = 1;
/// `outcome`: the island could not do what a call needs of it. The message says
/// what; this is never a panic of the program.
pub const FAILED: u32 = 2;

/// How the last call into the island ended.
enum Outcome {
    Returned,
    Panicked(String),
    Failed(String),
}

thread_local! {
    /// How the last call ended, kept until the next one.
    static OUTCOME: RefCell<Outcome> = const { RefCell::new(Outcome::Returned) };
    /// The bytes of the next call's arguments, which the host writes before it calls.
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// The bytes of the last call's answer, kept until the next call that has one.
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// Whether the thread is running an island function for its caller.
    static CALLED: Cell<bool> = const { Cell::new(false) };
}

static HOOK: Once = Once::new();

/// Prints nothing of a panic on the thread an island function runs on: the program that
/// called it reports the one that reaches it, once, and one the island catches itself never
/// reaches it. A thread the island spawned reports its panics as Rust does, through `report`.
/// An island compiled to abort ends where the panic is once this returns, so the host learns
/// of the panic here, from the outcome it reads when the island stops.
fn hook(
    report: Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send>,
) -> impl Fn(&PanicHookInfo<'_>) + Sync + Send + 'static {
    move |info| {
        if !CALLED.get() {
            report(info);
        } else if cfg!(panic = "abort") {
            OUTCOME.with(|slot| slot.replace(Outcome::Panicked(message_of(info.payload()))));
        }
    }
}

/// The message of a caught panic, which is its payload when that is text.
pub fn message_of(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        return (*message).to_owned();
    }
    payload
        .downcast_ref::<String>()
        .map_or_else(|| OPAQUE_PAYLOAD.to_owned(), String::clone)
}

/// Hands the host what the island has written so far. Rust holds a line back until it ends,
/// and the host must see it before whatever the program writes next.
fn flush() -> Result<(), String> {
    std::io::stdout()
        .flush()
        .map_err(|error| format!("the island could not flush stdout: {error}"))?;
    std::io::stderr()
        .flush()
        .map_err(|error| format!("the island could not flush stderr: {error}"))
}

/// Runs an island function for an export. A panic unwinds to here, with every destructor on
/// the way run, and the export returns a value of no meaning: the host reads the outcome
/// first and takes the value only when the call returned.
pub fn guarded<T: Default>(body: impl FnOnce() -> T) -> T {
    HOOK.call_once(|| panic::set_hook(Box::new(hook(panic::take_hook()))));
    // A call that stops the island where it stands sets no outcome of its own, so none is
    // left from the call before it.
    OUTCOME.with(|slot| slot.replace(Outcome::Returned));
    let called = CALLED.replace(true);
    let result = panic::catch_unwind(AssertUnwindSafe(body));
    CALLED.set(called);
    let (value, ended) = match result {
        Ok(value) => (value, Outcome::Returned),
        Err(payload) => (
            T::default(),
            Outcome::Panicked(message_of(payload.as_ref())),
        ),
    };
    let outcome = match (flush(), ended) {
        (Ok(()), ended) => ended,
        (Err(failure), Outcome::Panicked(message)) => {
            Outcome::Failed(format!("{failure}, after it panicked: {message}"))
        }
        (Err(failure), Outcome::Returned | Outcome::Failed(_)) => Outcome::Failed(failure),
    };
    OUTCOME.with(|slot| slot.replace(outcome));
    value
}

/// Runs an island function whose arguments or answer cross as bytes. `body` reads the
/// arguments the host wrote, runs the function, and writes its answer; what it could not
/// read or write is a failure of the call and never a panic of the program.
pub fn answered<Failure: Display>(body: impl FnOnce(&[u8], &mut Vec<u8>) -> Result<(), Failure>) {
    let input = INPUT.take();
    let mut output = OUTPUT.take();
    output.clear();
    let failed = guarded(|| {
        body(&input, &mut output)
            .err()
            .map(|failure| failure.to_string())
    });
    // The two buffers are kept for the calls that follow, which need them no larger.
    INPUT.set(input);
    OUTPUT.set(output);
    if let Some(failure) = failed {
        OUTCOME.with(|slot| slot.replace(Outcome::Failed(failure)));
    }
}

/// Makes room for the `length` bytes of the next call's arguments and says where: the host
/// writes them there. Null when the island has no room for them.
pub fn input(length: usize) -> *mut u8 {
    INPUT.with(|slot| {
        let mut input = slot.borrow_mut();
        input.clear();
        if input.try_reserve_exact(length).is_err() {
            return std::ptr::null_mut();
        }
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}

/// Where the bytes of the last call's answer start. They stay where they are until the next
/// call into the island.
pub fn output() -> *const u8 {
    OUTPUT.with(|slot| slot.borrow().as_ptr())
}

/// How many bytes the last call's answer is.
pub fn output_length() -> usize {
    OUTPUT.with(|slot| slot.borrow().len())
}

/// How the last call into the island ended: `RETURNED`, `PANICKED` or `FAILED`.
pub fn outcome() -> u32 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned => RETURNED,
        Outcome::Panicked(_) => PANICKED,
        Outcome::Failed(_) => FAILED,
    })
}

/// Where the message of the last call's panic or failure starts. It stays where it is until
/// the next call into the island.
pub fn message() -> *const u8 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned => std::ptr::null(),
        Outcome::Panicked(message) | Outcome::Failed(message) => message.as_ptr(),
    })
}

/// How many bytes of UTF-8 the message of the last call's panic or failure is.
pub fn message_length() -> usize {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned => 0,
        Outcome::Panicked(message) | Outcome::Failed(message) => message.len(),
    })
}
