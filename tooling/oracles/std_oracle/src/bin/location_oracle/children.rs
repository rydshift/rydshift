//! The cases that end or break the process they run in, each run as a child of the oracle and
//! reported through a hook that writes the location it is handed.
use std::io;
use std::process::{Command, Stdio};

use super::written;

struct PanicsOnDrop;
struct ChangesHook(HookChange);
struct AccessesDyingLocal;

#[derive(Clone, Copy)]
enum HookChange {
    Set,
    Take,
}

enum SpawnKind {
    Thread,
    Scoped,
}

thread_local! {
    static DYING_LOCAL: AccessesDyingLocal = const { AccessesDyingLocal };
}

impl Drop for PanicsOnDrop {
    fn drop(&mut self) {
        std::panic::resume_unwind(Box::new("panic while dropping"));
    }
}

impl Drop for ChangesHook {
    fn drop(&mut self) {
        match self.0 {
            HookChange::Set => std::panic::set_hook(Box::new(|_| {})),
            HookChange::Take => {
                let _hook = std::panic::take_hook();
            }
        }
    }
}

impl Drop for AccessesDyingLocal {
    fn drop(&mut self) {
        DYING_LOCAL.with(|_| {});
    }
}

/// Runs the case `mode` names, in the process the oracle started for it. The caller returns
/// once it does: a child never reaches the sites, so it never starts children of its own. A
/// case that does not panic is reported by its parent, which finds no location.
pub(crate) fn run(mode: &str) -> io::Result<()> {
    match mode {
        "cleanup" => panic_in_cleanup(),
        "thread-spawn" => thread_spawn_failure(SpawnKind::Thread),
        "scope-spawn" => thread_spawn_failure(SpawnKind::Scoped),
        "set-hook" => change_hook_while_panicking(HookChange::Set),
        "take-hook" => change_hook_while_panicking(HookChange::Take),
        // Panics later, as the thread-local is destroyed when the process exits.
        "dying-local" => access_dying_local(),
        "print-stdout" => broken_print(BrokenStream::Stdout),
        "print-stderr" => broken_print(BrokenStream::Stderr),
        "env-args-next" => invalid_argument(ArgumentEnd::Front),
        "env-args-next-back" => invalid_argument(ArgumentEnd::Back),
        other => return Err(io::Error::other(format!("unknown child mode `{other}`"))),
    }
    Ok(())
}

/// Records the cases that each need a process of their own.
pub(crate) fn record() -> io::Result<()> {
    super::record("panicInCleanup", child_location("cleanup"))?;
    super::record("threadSpawnFailure", child_location("thread-spawn"))?;
    super::record("scopeSpawnFailure", child_location("scope-spawn"))?;
    super::record("panicSetHook", child_location("set-hook"))?;
    super::record("panicTakeHook", child_location("take-hook"))?;
    super::record("threadLocalAccess", child_location("dying-local"))?;
    super::record(
        "printStdout",
        broken_print_location("print-stdout", BrokenStream::Stdout),
    )?;
    super::record(
        "printStderr",
        broken_print_location("print-stderr", BrokenStream::Stderr),
    )?;
    super::record("envArgsNext", invalid_argument_location("env-args-next"))?;
    super::record(
        "envArgsNextBack",
        invalid_argument_location("env-args-next-back"),
    )?;
    Ok(())
}

/// Which end of the arguments `env::Args` is stepped from.
enum ArgumentEnd {
    Front,
    Back,
}

/// The location `env::args` reports where the child's last argument is no UTF-8.
fn invalid_argument_location(mode: &str) -> io::Result<String> {
    use std::os::unix::ffi::OsStrExt;
    let executable = std::env::current_exe()?;
    let output = Command::new(executable)
        .arg(mode)
        .arg(std::ffi::OsStr::from_bytes(b"\xff"))
        .output()?;
    reported(&output.stderr, mode)
}

/// Steps the arguments to the last, which is no UTF-8, from the front or from the back.
fn invalid_argument(end: ArgumentEnd) {
    child_hook(BrokenStream::Stderr);
    let mut arguments = std::env::args();
    match end {
        ArgumentEnd::Front => arguments.for_each(drop),
        ArgumentEnd::Back => {
            let _last = arguments.next_back();
        }
    }
}

#[derive(Clone, Copy)]
enum BrokenStream {
    Stdout,
    Stderr,
}

fn child_location(mode: &str) -> io::Result<String> {
    let executable = std::env::current_exe()?;
    let output = Command::new(executable)
        .arg(mode)
        .env("RUST_MIN_STACK", usize::MAX.to_string())
        .output()?;
    reported(&output.stderr, mode)
}

fn broken_print_location(mode: &str, broken: BrokenStream) -> io::Result<String> {
    let executable = std::env::current_exe()?;
    let mut child = Command::new(executable)
        .arg(mode)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    match broken {
        BrokenStream::Stdout => drop(child.stdout.take()),
        BrokenStream::Stderr => drop(child.stderr.take()),
    }
    let output = child.wait_with_output()?;
    match broken {
        BrokenStream::Stdout => reported(&output.stderr, mode),
        BrokenStream::Stderr => reported(&output.stdout, mode),
    }
}

/// The first location a child's hook wrote: the panic the case makes, before any its cleanup
/// makes as it unwinds (a panic in a destructor reports `panic_in_cleanup` after it).
fn reported(stream: &[u8], mode: &str) -> io::Result<String> {
    String::from_utf8_lossy(stream)
        .lines()
        .find_map(|line| line.strip_prefix("LOCATION\t"))
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other(format!("the `{mode}` child reported no location")))
}

fn child_hook(stream: BrokenStream) {
    std::panic::set_hook(Box::new(move |info| {
        if let Some(location) = info.location() {
            match stream {
                BrokenStream::Stdout => println!("LOCATION\t{}", written(location)),
                BrokenStream::Stderr => eprintln!("LOCATION\t{}", written(location)),
            }
        }
    }));
}

fn panic_in_cleanup() {
    child_hook(BrokenStream::Stderr);
    let _panics = PanicsOnDrop;
    std::panic::resume_unwind(Box::new("first panic"));
}

fn change_hook_while_panicking(change: HookChange) {
    child_hook(BrokenStream::Stderr);
    let _change = ChangesHook(change);
    std::panic::resume_unwind(Box::new("first panic"));
}

fn access_dying_local() {
    child_hook(BrokenStream::Stderr);
    DYING_LOCAL.with(|_| {});
}

/// Prints to the stream the parent closed, the hook writing to the other one.
fn broken_print(broken: BrokenStream) {
    match broken {
        BrokenStream::Stdout => {
            child_hook(BrokenStream::Stderr);
            println!("{}", "x".repeat(1_000_000));
        }
        BrokenStream::Stderr => {
            child_hook(BrokenStream::Stdout);
            eprintln!("{}", "x".repeat(1_000_000));
        }
    }
}

fn thread_spawn_failure(kind: SpawnKind) {
    child_hook(BrokenStream::Stderr);
    match kind {
        SpawnKind::Thread => {
            let _handle = std::thread::spawn(std::thread::park);
        }
        SpawnKind::Scoped => {
            std::thread::scope(|scope| {
                let _handle = scope.spawn(std::thread::park);
            });
        }
    }
}
