//! The island's panic hook, in a process of its own: a hook is the whole process's.

use std::panic::{self, PanicHookInfo};
use std::sync::Mutex;
use std::thread;

use rydshift_island::support::{PANICKED, guarded, outcome};

/// The names of the threads whose panics reached the hook the island found in place.
static REPORTED: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn report(_info: &PanicHookInfo<'_>) {
    let name = thread::current().name().unwrap_or("").to_owned();
    if let Ok(mut reported) = REPORTED.lock() {
        reported.push(name);
    }
}

#[test]
fn a_thread_the_island_spawned_reports_its_panic_and_the_called_thread_does_not() {
    panic::set_hook(Box::new(report));
    let spawned = guarded(|| {
        thread::Builder::new()
            .name("spawned".to_owned())
            .spawn(|| panic!("in the spawned thread"))
            .is_ok_and(|handle| handle.join().is_err())
    });
    assert!(spawned);
    guarded(|| -> u32 { panic!("in the called thread") });
    assert_eq!(outcome(), PANICKED);
    let reported = REPORTED.lock().map(|reported| reported.clone());
    assert_eq!(reported.ok(), Some(vec!["spawned".to_owned()]));
}
