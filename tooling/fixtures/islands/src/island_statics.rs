//! A static that holds state, named by island code and by code that is translated: the island
//! holds the one value, and whatever else names it runs there too, as an island function where
//! translated code calls it. A destructor that names it takes its type's values to the island;
//! another trait impl's method that names it is an island function, and its type's values cross.
//! A generic function that names it is an island function too, its type parameter standing for
//! the program's type by a proxy.

use std::sync::Mutex;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log_in_the_island(entry: &str) {
    set_aside!();
    if let Ok(mut log) = LOG.lock() {
        log.push(entry.to_owned());
    }
}

fn read_in_the_program() -> u32 {
    LOG.lock()
        .map_or(0, |log| u32::try_from(log.len()).unwrap_or(u32::MAX))
}

fn last_entry() -> String {
    LOG.lock()
        .ok()
        .and_then(|log| log.last().cloned())
        .unwrap_or_default()
}

/// A count the program builds from a number, by its own impl.
struct Tally(u32);

impl From<u32> for Tally {
    fn from(count: u32) -> Self {
        Tally(count * 10)
    }
}

/// Generic, and naming the static: an island function, its type parameter standing for the
/// program's type by a proxy, which builds the count the program is given.
fn counted<Count: From<u32>>() -> Count {
    Count::from(
        LOG.lock()
            .map_or(0, |log| u32::try_from(log.len()).unwrap_or(u32::MAX)),
    )
}

/// Logs that it is dropped: only island code makes one.
struct Entry(&'static str);

impl Drop for Entry {
    fn drop(&mut self) {
        if let Ok(mut log) = LOG.lock() {
            log.push(format!("dropped {}", self.0));
        }
    }
}

fn hold_in_the_island() {
    set_aside!();
    let _entry = Entry("held");
}

/// A level parsed by an impl that names the static: the parse runs in the island, and a level,
/// which nothing else keeps there, crosses as bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Level(u8);

impl std::str::FromStr for Level {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if let Ok(mut log) = LOG.lock() {
            log.push(format!("parsed {text}"));
        }
        text.parse::<u8>()
            .map(Level)
            .map_err(|error| error.to_string())
    }
}

pub fn main() {
    println!("before: {}", read_in_the_program());
    log_in_the_island("first");
    log_in_the_island("second");
    println!("after: {} {:?}", read_in_the_program(), last_entry());
    let tally: Tally = counted();
    let wide: u64 = counted();
    println!("counted: {} {wide}", tally.0);
    hold_in_the_island();
    println!("dropped: {} {:?}", read_in_the_program(), last_entry());
    let level: Result<Level, String> = "7".parse();
    let bad = "seven".parse::<Level>();
    println!(
        "parsed: {level:?} {bad:?} {:?}",
        level.as_ref().map(|held| held.0 + 1)
    );
    println!("logged: {} {:?}", read_in_the_program(), last_entry());
}
