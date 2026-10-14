use std::future::Future;
use std::path::Path;
use std::task::{Context, Poll, Waker};

use mirror_island::support::message_of;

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

/// Runs an entry, and sends the message of a panic that ends it to `path` in place of
/// stderr, so whoever runs the probe reads the message itself and not a rendering of it
/// between the program's own output. A panic the entry catches itself ends nothing and is
/// not reported.
fn run_reporting_to(run: fn(), path: &Path) {
    std::panic::set_hook(Box::new(|_| {}));
    if let Err(payload) = std::panic::catch_unwind(run) {
        if let Err(error) = std::fs::write(path, message_of(payload.as_ref())) {
            eprintln!("fixture-probe: cannot write {}: {error}", path.display());
        }
        std::panic::resume_unwind(payload);
    }
}

fn main() {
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
