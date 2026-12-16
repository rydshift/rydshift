//@ flags: --islands
//@ backend: typescript
// A static that holds state is one value of the program. Once island code reaches one, the
// island holds it, and whatever else names it runs in the island too: here a generic function
// bound by a trait whose method takes a pointer, which no proxy stands for, so it cannot be an
// island function, and the static would be held twice. One that a proxy stands for crosses
// (`fixtures_islands::island_statics`).
// The method's pointer is a need of its own, and of each function that hands it one.
// A function that names a static more than once, here through a static of its own as a macro's
// call site does, is said so of once, by its own name.
// A static that holds no state is the same value on both sides, and one that only island code
// reaches is the island's alone.

use std::ptr::NonNull;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

/// What reads the bytes between two pointers, which the program's side cannot reach.
pub trait Searched {
    fn find(&self, start: NonNull<u8>) -> usize;
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `find` cannot be one: it is a method its trait requires
}

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
//~^ ERROR rydshift: the static `LOG` holds state that island code reaches, so `read_in_the_program`, which names it, runs in the island, and it cannot be an island function: it is generic, and its type parameter `Source` is bound by `crate::Searched`, whose method `find` takes a `std::ptr::NonNull<u8>`

static LIMIT: usize = 10;

static TICKETS: AtomicU32 = AtomicU32::new(0);
//~^ ERROR rydshift: the static `TICKETS` holds state that island code reaches, so `counted`, which names it, runs in the island, and it cannot be an island function: it is generic, and its type parameter `Source` is bound by `crate::Searched`, whose method `find` takes a `std::ptr::NonNull<u8>`

pub fn log_in_the_island(entry: &str) {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    if let Ok(mut log) = LOG.lock()
        && log.len() < LIMIT
    {
        log.push(entry.to_owned());
    }
}

pub fn read_in_the_program<Source: Searched>(source: &Source) -> (usize, usize) {
    (
        LOG.lock().map_or(0, |log| log.len().min(LIMIT)),
        source.find(NonNull::dangling()),
        //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `read_in_the_program` cannot be one: it is generic, and its type parameter `Source` is bound by `crate::Searched`, whose method `find` takes a `std::ptr::NonNull<u8>`
    )
}

pub fn ticket() -> u32 {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    TICKETS.fetch_add(1, Ordering::Relaxed)
}

pub fn counted<Source: Searched>(source: &Source) -> usize {
    static SEEN: &AtomicU32 = &TICKETS;
    let seen = SEEN.load(Ordering::Relaxed) + TICKETS.load(Ordering::Relaxed);
    usize::try_from(seen).unwrap_or(usize::MAX) + source.find(NonNull::dangling())
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `counted` cannot be one: it is generic, and its type parameter `Source` is bound by `crate::Searched`, whose method `find` takes a `std::ptr::NonNull<u8>`
}
