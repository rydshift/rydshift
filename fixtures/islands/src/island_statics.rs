//! A static that holds state, named by island code and by code that is translated: the island
//! holds the one value, and whatever else names it runs there too, as an island function where
//! translated code calls it. A destructor that names it takes its type's values to the island.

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

pub fn main() {
    println!("before: {}", read_in_the_program());
    log_in_the_island("first");
    log_in_the_island("second");
    println!("after: {} {:?}", read_in_the_program(), last_entry());
    hold_in_the_island();
    println!("dropped: {} {:?}", read_in_the_program(), last_entry());
}
