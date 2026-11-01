//! The locations of panics raised inside Rust's standard library rather than at a tracked caller.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::io;
use std::panic::{AssertUnwindSafe, Location};
use std::process::Command;
use std::sync::{Arc, Mutex};

struct PanicsOnDrop;

impl Drop for PanicsOnDrop {
    fn drop(&mut self) {
        std::panic::resume_unwind(Box::new("panic while dropping"));
    }
}

fn caught_location(operation: impl FnOnce()) -> io::Result<String> {
    let found = Arc::new(Mutex::new(None));
    let recorded = Arc::clone(&found);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(location) = info.location()
            && let Ok(mut held) = recorded.lock()
        {
            *held = Some(written(location));
        }
    }));
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(operation));
    std::panic::set_hook(previous);
    if outcome.is_ok() {
        return Err(io::Error::other(
            "the location oracle's operation did not panic",
        ));
    }
    let location = found.lock().ok().and_then(|held| held.clone());
    location.ok_or_else(|| io::Error::other("the panic hook reported no location"))
}

fn written(location: &Location<'_>) -> String {
    format!(
        "{}\t{}\t{}",
        location.file(),
        location.line(),
        location.column()
    )
}

fn child_location(mode: &str) -> io::Result<String> {
    let executable = std::env::current_exe()?;
    let output = Command::new(executable)
        .arg(mode)
        .env("RUST_MIN_STACK", usize::MAX.to_string())
        .output()?;
    text(&output.stderr)
        .lines()
        .filter_map(|line| line.strip_prefix("LOCATION\t"))
        .next_back()
        .map(str::to_owned)
        .ok_or_else(|| io::Error::other(format!("the `{mode}` child reported no location")))
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn child_hook() {
    std::panic::set_hook(Box::new(|info| {
        if let Some(location) = info.location() {
            eprintln!("LOCATION\t{}", written(location));
        }
    }));
}

fn panic_in_cleanup() {
    child_hook();
    let _panics = PanicsOnDrop;
    std::panic::resume_unwind(Box::new("first panic"));
}

enum SpawnKind {
    Thread,
    Scoped,
}

fn thread_spawn_failure(kind: SpawnKind) {
    child_hook();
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

fn record(name: &str, location: io::Result<String>) -> io::Result<()> {
    let location = location.map_err(|error| io::Error::other(format!("`{name}`: {error}")))?;
    println!("{name}\t{location}");
    Ok(())
}

fn main() -> io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("cleanup") => panic_in_cleanup(),
        Some("thread-spawn") => thread_spawn_failure(SpawnKind::Thread),
        Some("scope-spawn") => thread_spawn_failure(SpawnKind::Scoped),
        Some(other) => return Err(io::Error::other(format!("unknown child mode `{other}`"))),
        None => {}
    }

    record(
        "integerSumOverflow",
        caught_location(|| {
            let _sum = [i8::MAX, 1].into_iter().sum::<i8>();
        }),
    )?;
    record(
        "integerProductOverflow",
        caught_location(|| {
            let _product = [i8::MAX, 2].into_iter().product::<i8>();
        }),
    )?;
    record(
        "integerPowOverflow",
        caught_location(|| {
            let _power = 2_i8.pow(8);
        }),
    )?;
    record(
        "capacityOverflow",
        caught_location(|| {
            let _vector = Vec::<u8>::with_capacity(usize::MAX);
        }),
    )?;
    record(
        "sliceRepeatCapacityOverflow",
        caught_location(|| {
            let _repeated = b"0123456789abcdef".repeat(usize::MAX);
        }),
    )?;
    record(
        "hashTableCapacityOverflow",
        caught_location(|| {
            let _map = HashMap::<u8, u8>::with_capacity(usize::MAX);
        }),
    )?;
    record(
        "sortOrderViolation",
        caught_location(|| {
            // Answers that no order gives, which the merge of Rust's small sort detects.
            let mut values: Vec<u64> = (0..32_u64)
                .map(|index| index.wrapping_mul(2_654_435_761) % 97)
                .collect();
            let mut state = 0_u64;
            values.sort_by(|_, _| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                if state >> 63 == 0 {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            });
        }),
    )?;
    record("panicInCleanup", child_location("cleanup"))?;
    record("threadSpawnFailure", child_location("thread-spawn"))?;
    record("scopeSpawnFailure", child_location("scope-spawn"))?;
    Ok(())
}
