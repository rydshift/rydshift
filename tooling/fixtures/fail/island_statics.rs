//@ flags: --islands
//@ backend: typescript
// A static that holds state is one value of the program. Once island code reaches one, the
// island holds it, and whatever else names it runs in the island too: here a generic function
// bound by `Copy`, which no proxy stands for, so it cannot be an island function, and the
// static would be held twice. A function of one signature crosses
// (`fixtures_islands::island_statics`).
// A function that names a static more than once, here through a static of its own as a macro's
// call site does, is said so of once, by its own name.
// A static that holds no state is the same value on both sides, and one that only island code
// reaches is the island's alone.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
//~^ ERROR rydshift: the static `LOG` holds state that island code reaches, so `read_in_the_program`, which names it, runs in the island, and it cannot be an island function: it is generic, and its type parameter `Count` is bound by `Copy`, and a value of the program's is dropped by the program

static LIMIT: usize = 10;

static TICKETS: AtomicU32 = AtomicU32::new(0);
//~^ ERROR rydshift: the static `TICKETS` holds state that island code reaches, so `counted`, which names it, runs in the island, and it cannot be an island function: it is generic, and its type parameter `Count` is bound by `Copy`, and a value of the program's is dropped by the program

pub fn log_in_the_island(entry: &str) {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    if let Ok(mut log) = LOG.lock()
        && log.len() < LIMIT
    {
        log.push(entry.to_owned());
    }
}

pub fn read_in_the_program<Count: Copy + From<u8>>() -> (usize, Count) {
    (LOG.lock().map_or(0, |log| log.len().min(LIMIT)), Count::from(0))
}

pub fn ticket() -> u32 {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    TICKETS.fetch_add(1, Ordering::Relaxed)
}

pub fn counted<Count: Copy + From<u32>>() -> Count {
    static SEEN: &AtomicU32 = &TICKETS;
    Count::from(SEEN.load(Ordering::Relaxed) + TICKETS.load(Ordering::Relaxed))
}
