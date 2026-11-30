use std::future::Future;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use rydshift_island::support::message_of;

/// One entry of a fixture module: `<package>::<module>::<name>`.
struct Entry {
    package: &'static str,
    module: &'static str,
    name: &'static str,
    run: fn(),
}

include!(concat!(env!("OUT_DIR"), "/fixture_dispatch.rs"));

/// Polls `future` with a waker that does nothing until it is ready: an async entry runs as a
/// program that blocks on it, the way the runtime's `Future.drive` runs the generated one.
fn block_on<T>(future: impl Future<Output = T>) -> T {
    let mut future = std::pin::pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn usage() {
    eprintln!("usage: fixture-probe --list | <package> <module> <entry> [<panic-file>]");
}

/// Runs an entry, and sends the location and message of a panic that ends it to `path` in place of
/// stderr, so whoever runs the probe reads the message itself and not a rendering of it
/// between the program's own output. A panic the entry catches itself ends nothing and is
/// not reported.
fn run_reporting_to(run: fn(), path: &Path) {
    let location = Arc::new(Mutex::new(None));
    let recorded = Arc::clone(&location);
    std::panic::set_hook(Box::new(move |info| {
        let Some(at) = info.location() else { return };
        if let Ok(mut held) = recorded.lock() {
            *held = Some(format!("{}:{}:{}", at.file(), at.line(), at.column()));
        }
    }));
    if let Err(payload) = std::panic::catch_unwind(run) {
        let message = message_of(payload.as_ref());
        let report = location
            .lock()
            .ok()
            .and_then(|held| held.clone())
            .map_or(message.clone(), |at| format!("{at}\n{message}"));
        if let Err(error) = std::fs::write(path, report) {
            eprintln!("fixture-probe: cannot write {}: {error}", path.display());
        }
        std::panic::resume_unwind(payload);
    }
}

fn main() {
    // The float functions are Rust's own libm's, not the platform's
    // (`tooling/oracles/reference_math`).
    reference_math::linked();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let (package, module, name, panic_file) = match arguments.as_slice() {
        [list] if list == "--list" => {
            for entry in ENTRIES {
                println!("{} {} {}", entry.package, entry.module, entry.name);
            }
            return;
        }
        [package, module, name] => (package, module, name, None),
        [package, module, name, panic_file] => (package, module, name, Some(panic_file)),
        _ => {
            usage();
            std::process::exit(2);
        }
    };
    let Some(entry) = ENTRIES
        .iter()
        .find(|entry| entry.package == package && entry.module == module && entry.name == name)
    else {
        eprintln!("unknown fixture entry `{package}::{module}::{name}`");
        std::process::exit(2);
    };
    match panic_file {
        Some(panic_file) => run_reporting_to(entry.run, Path::new(panic_file)),
        None => (entry.run)(),
    }
}
