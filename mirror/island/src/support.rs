//! What a crate with islands stands on. This file is injected, as it is, into the crate an
//! island is compiled from, so it names nothing but `std` and nothing by its own path.
//!
//! An island function is reached through an export that runs it inside `guarded`. A call
//! either returns, panics or fails, and the host asks which through `__rydshift_outcome`
//! before it trusts what the export gave back.

use std::any::Any;
use std::cell::RefCell;
use std::io::Write;
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::Once;

/// What a panic is reported as when its payload is not a string, as Rust's own hook does.
const OPAQUE_PAYLOAD: &str = "Box<dyn Any>";

/// `__rydshift_outcome`: the call returned, and what the export gave back is its value.
pub const RETURNED: u32 = 0;
/// `__rydshift_outcome`: the call panicked. The message is the panic's.
pub const PANICKED: u32 = 1;
/// `__rydshift_outcome`: the island could not do what a call needs of it. The message says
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
    /// The message of the panic in flight, left by the hook for whoever catches it.
    static MESSAGE: RefCell<Option<String>> = const { RefCell::new(None) };
}

static HOOK: Once = Once::new();

/// Keeps a panic's message and prints nothing: the program that called the island reports
/// the panic itself, once.
fn remember(info: &PanicHookInfo<'_>) {
    let message = info.payload_as_str().unwrap_or(OPAQUE_PAYLOAD).to_owned();
    MESSAGE.with(|slot| slot.replace(Some(message)));
}

/// The message of a caught panic: what the hook kept, or what the payload says when it was
/// raised without the hook.
fn message_of(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = MESSAGE.with(RefCell::take) {
        return message;
    }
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
    HOOK.call_once(|| panic::set_hook(Box::new(remember)));
    MESSAGE.with(|slot| slot.replace(None));
    let result = panic::catch_unwind(AssertUnwindSafe(body));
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

/// How the last call into the island ended: `RETURNED`, `PANICKED` or `FAILED`.
#[unsafe(no_mangle)]
pub extern "C" fn __rydshift_outcome() -> u32 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned => RETURNED,
        Outcome::Panicked(_) => PANICKED,
        Outcome::Failed(_) => FAILED,
    })
}

/// Where the message of the last call's panic or failure starts. It stays where it is until
/// the next call into the island.
#[unsafe(no_mangle)]
pub extern "C" fn __rydshift_message() -> *const u8 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned => std::ptr::null(),
        Outcome::Panicked(message) | Outcome::Failed(message) => message.as_ptr(),
    })
}

/// How many bytes of UTF-8 the message of the last call's panic or failure is.
#[unsafe(no_mangle)]
pub extern "C" fn __rydshift_message_length() -> usize {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned => 0,
        Outcome::Panicked(message) | Outcome::Failed(message) => message.len(),
    })
}
