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

use crate::__rydshift_extern_std::cell::{Cell, RefCell};
use crate::__rydshift_extern_std::fmt::Display;
use crate::__rydshift_extern_std::io::Write;
use crate::__rydshift_extern_std::panic::{self, AssertUnwindSafe, Location, PanicHookInfo};
use crate::__rydshift_extern_std::sync::Once;
use crate::__rydshift_extern_std::{any::Any, borrow::ToOwned, string::ToString};
use crate::__rydshift_extern_std::{boxed::Box, format, string::String, thread_local, vec::Vec};

/// What a panic is reported as when its payload is not a string, as Rust's own hook does.
const OPAQUE_PAYLOAD: &str = "Box<dyn Any>";

/// `outcome`: the call returned, and what the export gave back is its value.
pub const RETURNED: u32 = 0;
/// `outcome`: the call panicked. The message is the panic's.
pub const PANICKED: u32 = 1;
/// `outcome`: the island could not do what a call needs of it. The message says
/// what; this is never a panic of the program.
pub const FAILED: u32 = 2;
/// `outcome`: a panic of the program's own code, which the island reached through a value of
/// the program's, unwound through the island to here. The host throws the panic it keeps by
/// `program_panic`, which the program reported where it began.
pub const PROGRAM: u32 = 3;

/// How the last call into the island ended.
enum Outcome {
    Returned,
    Panicked(PanicReport),
    Failed(String),
    Program(u64),
}

/// What the host needs to raise a panic where Rust says it began.
struct PanicReport {
    message: String,
    location: Option<PanicLocation>,
}

/// The name and the identifier the host knows the calling thread by.
struct CallerThread {
    name: String,
    id: u64,
}

/// An owned copy of the location the panic hook is lent.
#[derive(Clone)]
struct PanicLocation {
    file: String,
    line: u32,
    column: u32,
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
    /// The location of the latest panic begun during the current call.
    static PANIC_LOCATION: RefCell<Option<PanicLocation>> = const { RefCell::new(None) };
    /// Where the current call's export calls a `#[track_caller]` function, on its line.
    static TRACKED: Cell<Option<&'static Location<'static>>> = const { Cell::new(None) };
    /// Where the program called the function of the next call, which a native host says.
    static CALLER_SITE: RefCell<Option<PanicLocation>> = const { RefCell::new(None) };
    /// The same, of the current call.
    static CURRENT_SITE: RefCell<Option<PanicLocation>> = const { RefCell::new(None) };
    /// What the host calls the thread, which std, never having started it, does not know.
    static CALLER_THREAD: RefCell<Option<CallerThread>> = const { RefCell::new(None) };
    /// The program's panic unwinding through the island, by the host's number for it, and
    /// where its payload is: one the island catches and unwinds again is the same payload.
    static PROGRAM_PANIC: Cell<Option<(u64, usize)>> = const { Cell::new(None) };
}

static HOOK: Once = Once::new();

/// Prints nothing of a panic on the thread an island function runs on: the program that
/// called it reports the one that reaches it, once, and one the island catches itself never
/// reaches it. A thread the island spawned reports its panics as Rust does, through `report`.
/// An island compiled to abort ends where the panic is once this returns. In WebAssembly only
/// the island stops, and its host learns of the panic from the outcome it reads then; a native
/// island ends the process with it, so it reports the panic itself, as Rust does, on the thread
/// the host named.
fn hook(
    report: Box<dyn Fn(&PanicHookInfo<'_>) + Sync + Send>,
) -> impl Fn(&PanicHookInfo<'_>) + Sync + Send + 'static {
    move |info| {
        // A panic of the island's own begins: one of the program's unwinding is no longer it.
        PROGRAM_PANIC.set(None);
        if CALLED.get() && cfg!(panic = "abort") && !cfg!(target_family = "wasm") {
            let named = CALLER_THREAD.with(|slot| {
                slot.borrow()
                    .as_ref()
                    .is_some_and(|thread| reported(info, located(info).as_ref(), thread))
            });
            if !named {
                report(info);
            }
        } else if !CALLED.get() {
            report(info);
        } else {
            let location = located(info);
            PANIC_LOCATION.with(|slot| slot.replace(location));
            if cfg!(panic = "abort") {
                let location = PANIC_LOCATION.take();
                OUTCOME.with(|slot| {
                    slot.replace(Outcome::Panicked(PanicReport {
                        message: message_of(info.payload()),
                        location,
                    }))
                });
            }
        }
    }
}

/// Where the panic `info` describes began. One located on the line where the export calls a
/// `#[track_caller]` function is the caller's: where the host said the program called it, or
/// none, and the host raises the panic where the program called.
fn located(info: &PanicHookInfo<'_>) -> Option<PanicLocation> {
    let location = info.location()?;
    if TRACKED
        .get()
        .is_some_and(|site| site.file() == location.file() && site.line() == location.line())
    {
        return CURRENT_SITE.with(|slot| slot.borrow().clone());
    }
    Some(PanicLocation {
        file: location.file().to_owned(),
        line: location.line(),
        column: location.column(),
    })
}

/// Writes what Rust's default hook writes of the panic `info` describes, begun at `location`, on
/// the thread the host calls `thread`, and the note on backtraces, which a process that aborts
/// writes once. False where the panic has no location, which the default hook then reports.
fn reported(
    info: &PanicHookInfo<'_>,
    location: Option<&PanicLocation>,
    thread: &CallerThread,
) -> bool {
    let Some(location) = location else {
        return false;
    };
    // A report standard error refuses has nowhere else to go, as the default hook's has not.
    let _ = write!(
        std::io::stderr().lock(),
        "\nthread '{}' ({}) panicked at {}:{}:{}:\n{}\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n",
        thread.name,
        thread.id,
        location.file,
        location.line,
        location.column,
        message_of(info.payload()),
    );
    true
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
    PANIC_LOCATION.with(|slot| slot.replace(None));
    let called = CALLED.replace(true);
    let tracked = TRACKED.replace(None);
    let site = CURRENT_SITE.replace(CALLER_SITE.take());
    let result = panic::catch_unwind(AssertUnwindSafe(body));
    CALLED.set(called);
    TRACKED.set(tracked);
    CURRENT_SITE.replace(site);
    let (value, ended) = match result {
        Ok(value) => (value, Outcome::Returned),
        Err(payload)
            if PROGRAM_PANIC.get().map(|(_, at)| at) == Some(address_of(payload.as_ref())) =>
        {
            let panic = PROGRAM_PANIC
                .take()
                .map(|(panic, _)| panic)
                .unwrap_or_default();
            (T::default(), Outcome::Program(panic))
        }
        Err(payload) => {
            // The location is taken before the message is written, which may format an error
            // of the host's that calls into the island again, and that call keeps its own.
            let location = PANIC_LOCATION.take();
            (
                T::default(),
                Outcome::Panicked(PanicReport {
                    message: message_of(payload.as_ref()),
                    location,
                }),
            )
        }
    };
    // A native island shares the program's standard output (`write_out`), whose line buffer
    // holds a line until it ends, as Rust's does; a WebAssembly island's host writes its own.
    let flushed = if cfg!(target_family = "wasm") {
        flush()
    } else {
        Ok(())
    };
    let outcome = match (flushed, ended) {
        (Ok(()), ended) => ended,
        (Err(failure), Outcome::Panicked(panic)) => {
            Outcome::Failed(format!("{failure}, after it panicked: {}", panic.message))
        }
        (Err(failure), Outcome::Program(_)) => {
            Outcome::Failed(format!("{failure}, after the program panicked"))
        }
        (Err(failure), Outcome::Returned | Outcome::Failed(_)) => Outcome::Failed(failure),
    };
    OUTCOME.with(|slot| slot.replace(outcome));
    value
}

/// Says where the export calls a `#[track_caller]` function: `site` is on the call's line.
pub fn tracked(site: &'static Location<'static>) {
    TRACKED.set(Some(site));
}

/// Keeps where the program calls the function of its next call, at `line` and `column` of the
/// file whose name the host wrote as the input, for a panic located at that call to report.
pub fn caller_site(line: u32, column: u32) {
    // A name that is not UTF-8, which no Rust file's is, leaves the site unknown, and the host
    // raises the panic where the program called, as it would at the site.
    let file = INPUT.with(|input| String::from_utf8(input.borrow().clone()).ok());
    CALLER_SITE.with(|slot| {
        slot.replace(file.map(|file| PanicLocation { file, line, column }));
    });
}

/// Where a panic's payload is, which tells one apart from another.
fn address_of(payload: &(dyn Any + Send)) -> usize {
    std::ptr::from_ref(payload).cast::<()>().addr()
}

/// Unwinds through the island the panic the program's code began, which the host keeps by
/// `panic`, with its message as the payload: island code that catches it reads it as Rust's
/// does, and one that reaches the export is thrown again as the program's own.
pub fn program_panicked(panic: u64, message: String) -> ! {
    let payload: Box<dyn Any + Send> = Box::new(message);
    PROGRAM_PANIC.set(Some((panic, address_of(payload.as_ref()))));
    panic::resume_unwind(payload)
}

/// Ends the program where the host broke what a call of the program's implementation answers,
/// which no Rust program meets and none could go on from, saying why.
pub fn host_broke(failure: &dyn Display) -> ! {
    // A report standard error refuses has nowhere else to go.
    let _ = writeln!(
        std::io::stderr().lock(),
        "rydshift: {failure}, so the island aborts"
    );
    std::process::abort()
}

/// The host's number for the program's panic that reached the export, which it keeps.
pub fn program_panic() -> u64 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Program(panic) => *panic,
        Outcome::Returned | Outcome::Panicked(_) | Outcome::Failed(_) => 0,
    })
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

/// Writes the bytes the host put where `input` said to standard output, behind what of a line
/// waits there: a program whose island is native writes all of its standard output through
/// the island's, so the two keep one line buffer, as one Rust program has. A stream that
/// refuses them is what `print!` panics with.
pub fn write_out() {
    let input = INPUT.take();
    let outcome = match std::io::stdout().write_all(&input) {
        Ok(()) => Outcome::Returned,
        Err(error) => Outcome::Panicked(PanicReport {
            message: format!("failed printing to stdout: {error}"),
            location: None,
        }),
    };
    INPUT.set(input);
    OUTCOME.with(|slot| slot.replace(outcome));
}

/// Takes what the host calls the calling thread, which it wrote where `input` said: the eight
/// bytes of its identifier, little-endian, then its name in UTF-8.
pub fn name_thread() {
    let input = INPUT.take();
    let outcome = match input.split_first_chunk::<8>() {
        Some((id, name)) => match std::str::from_utf8(name) {
            Ok(name) => {
                CALLER_THREAD.set(Some(CallerThread {
                    name: name.to_owned(),
                    id: u64::from_le_bytes(*id),
                }));
                Outcome::Returned
            }
            Err(error) => Outcome::Failed(format!(
                "the host named the thread in other than UTF-8: {error}"
            )),
        },
        None => Outcome::Failed("the host named the thread without its identifier".to_owned()),
    };
    INPUT.set(input);
    OUTCOME.with(|slot| slot.replace(outcome));
}

/// Writes what of a line waits on standard output, as a Rust program's does once it ends; it
/// ignores a stream that refuses it then.
pub fn flush_out() {
    let _ = std::io::stdout().flush();
    OUTCOME.with(|slot| slot.replace(Outcome::Returned));
}

/// Ends the island's main thread as the program's ends: a WebAssembly island's main thread
/// never exits, so it runs what wasi-libc runs as a thread exits, the destructors of the thread's
/// keys, one of which is the standard library's, which drops each `thread_local!` value the
/// thread made, in Rust's order. A native island's main thread is the process's own, whose
/// values the process drops as it exits. The thread's values are gone afterwards, the support's
/// own among them, so it leaves no outcome: a destructor that panics aborts, as Rust's does.
pub fn end_main_thread() {
    #[cfg(target_family = "wasm")]
    {
        unsafe extern "C" {
            fn __pthread_tsd_run_dtors();
        }
        // SAFETY: wasi-libc's own thread exit calls this on the exiting thread, with nothing of
        // the thread running after it; the host calls this once, after the program's last call
        // on the island's main thread.
        unsafe { __pthread_tsd_run_dtors() };
    }
    // What of a line waits is written as a Rust program's is as it ends, which ignores a
    // stream that refuses it then.
    let _ = std::io::stdout().flush();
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
        Outcome::Program(_) => PROGRAM,
    })
}

/// Where the message of the last call's panic or failure starts. It stays where it is until
/// the next call into the island.
pub fn message() -> *const u8 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned | Outcome::Program(_) => std::ptr::null(),
        Outcome::Panicked(panic) => panic.message.as_ptr(),
        Outcome::Failed(message) => message.as_ptr(),
    })
}

/// How many bytes of UTF-8 the message of the last call's panic or failure is.
pub fn message_length() -> usize {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Returned | Outcome::Program(_) => 0,
        Outcome::Panicked(panic) => panic.message.len(),
        Outcome::Failed(message) => message.len(),
    })
}

/// Where the file name of the last panic starts, or null when no location was available.
pub fn location_file() -> *const u8 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Panicked(PanicReport {
            location: Some(location),
            ..
        }) => location.file.as_ptr(),
        Outcome::Returned | Outcome::Panicked(_) | Outcome::Failed(_) | Outcome::Program(_) => {
            std::ptr::null()
        }
    })
}

/// How many UTF-8 bytes the last panic's file name has.
pub fn location_file_length() -> usize {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Panicked(PanicReport {
            location: Some(location),
            ..
        }) => location.file.len(),
        Outcome::Returned | Outcome::Panicked(_) | Outcome::Failed(_) | Outcome::Program(_) => 0,
    })
}

/// The one-based line of the last panic, or zero when no location was available.
pub fn location_line() -> u32 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Panicked(PanicReport {
            location: Some(location),
            ..
        }) => location.line,
        Outcome::Returned | Outcome::Panicked(_) | Outcome::Failed(_) | Outcome::Program(_) => 0,
    })
}

/// The one-based column of the last panic, or zero when no location was available.
pub fn location_column() -> u32 {
    OUTCOME.with(|slot| match &*slot.borrow() {
        Outcome::Panicked(PanicReport {
            location: Some(location),
            ..
        }) => location.column,
        Outcome::Returned | Outcome::Panicked(_) | Outcome::Failed(_) | Outcome::Program(_) => 0,
    })
}
