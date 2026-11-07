//@ flags: --islands
//@ backend: typescript
// A static that holds state is one value of the program. Once island code reaches one, the
// island holds it, and whatever else names it runs in the island too: here a function whose
// `usize` cannot cross to a 32-bit island, so it cannot be an island function, and the static
// would be held twice. Swift's island is 64-bit, where the function crosses
// (`fixtures_islands::island_statics`).
// A static that holds no state is the same value on both sides, and one that only island code
// reaches is the island's alone.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
//~^ ERROR rydshift: the static `LOG` holds state that island code reaches, so `read_in_the_program`, which names it, runs in the island, and it cannot be an island function: a `usize` is 64 bits where the crate is analysed and 32 in the island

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
