//@ flags: --islands
// A static that holds state is one value of the program. When island code and translated code
// both reach one, each would hold a copy of its own, and neither would see what the other
// changed. A static that holds no state is the same value on both sides, and one that only
// island code reaches is the island's alone.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
//~^ ERROR rydshift: the static `LOG` holds state, and both island code and translated code reach it: each would hold a copy of its own

static LIMIT: usize = 10;

static TICKETS: AtomicU32 = AtomicU32::new(0);

pub fn log_in_the_island(entry: &str) {
    let _ = std::mem::size_of::<u8>();
    if let Ok(mut log) = LOG.lock()
        && log.len() < LIMIT
    {
        log.push(entry.to_owned());
    }
}

pub fn read_in_the_program() -> usize {
    LOG.lock().map_or(0, |log| log.len().min(LIMIT))
}

pub fn ticket() -> u32 {
    let _ = std::mem::size_of::<u8>();
    TICKETS.fetch_add(1, Ordering::Relaxed)
}
