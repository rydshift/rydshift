//! Covers: fixtures_islands::island_statics, fixtures_islands::island_thread_locals,
//! fixtures_islands::island_capacities.
//! State an island holds: a static named by island code and translated code alike, which the
//! island holds once, so whatever names it runs there, a destructor naming it included, and a
//! trait impl's method, whose type's values cross, and generic functions, one bound by `Copy`
//! among them, each type parameter standing for the program's type by a proxy;
//! `thread_local!` values with destructors made by island code and by code that is translated
//! otherwise, in turn, which the thread drops in one list, the last made first, so the island
//! holds every key and runs what names them; and the capacities of vectors and
//! strings given, returned and lent mutably across the boundary.

use crate::aside::set_aside;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log_in_the_island(entry: &str) {
    set_aside!();
    if let Ok(mut log) = LOG.lock() {
        log.push(entry.to_owned());
    }
}

fn logged() -> (u32, String) {
    LOG.lock().map_or((0, String::new()), |log| {
        (
            u32::try_from(log.len()).unwrap_or(u32::MAX),
            log.last().cloned().unwrap_or_default(),
        )
    })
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

static TICKETS: AtomicU32 = AtomicU32::new(0);

fn ticket() -> u32 {
    set_aside!();
    TICKETS.fetch_add(1, Ordering::Relaxed)
}

/// A count the program copies, which it builds from a number by its own impl.
#[derive(Clone, Copy, Debug)]
#[expect(dead_code, reason = "the case reads the count by printing it")]
struct Ticks(u32);

impl From<u32> for Ticks {
    fn from(count: u32) -> Self {
        Ticks(count + 100)
    }
}

/// Generic over a count bound by `Copy`, and naming the static twice, once through a static of
/// its own: an island function, its type parameter standing for the program's type by a proxy.
fn copied_count<Count: Copy + From<u32>>() -> (Count, Count) {
    static SEEN: &AtomicU32 = &TICKETS;
    let count = Count::from(SEEN.load(Ordering::Relaxed) + TICKETS.load(Ordering::Relaxed));
    (count, count)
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

/// A value that says when it is dropped.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

thread_local! {
    #[expect(clippy::missing_const_for_thread_local, reason = "the value is made the first time the thread reads it")]
    static FIRST: Noisy = Noisy("first");
    #[expect(clippy::missing_const_for_thread_local, reason = "the value is made the first time the thread reads it")]
    static SECOND: Noisy = Noisy("second");
    #[expect(clippy::missing_const_for_thread_local, reason = "the value is made the first time the thread reads it")]
    static THIRD: Noisy = Noisy("third");
}

fn made_in_the_island() {
    set_aside!();
    SECOND.with(|second| println!("made {}", second.0));
}

fn roomy() -> (Vec<u32>, Vec<u8>, Vec<()>, String) {
    set_aside!();
    let mut words = Vec::with_capacity(10);
    words.extend([4, 8]);
    let mut bytes = Vec::with_capacity(12);
    bytes.push(3);
    let mut units = Vec::with_capacity(7);
    units.push(());
    let mut text = String::with_capacity(11);
    text.push_str("hi");
    (words, bytes, units, text)
}

fn capacities(words: Vec<u32>, text: String) -> (u64, u64) {
    set_aside!();
    (
        u64::try_from(words.capacity()).unwrap_or(u64::MAX),
        u64::try_from(text.capacity()).unwrap_or(u64::MAX),
    )
}

fn grown(words: &mut Vec<u32>, text: &mut String) -> (u64, u64) {
    set_aside!();
    let before = (
        u64::try_from(words.capacity()).unwrap_or(u64::MAX),
        u64::try_from(text.capacity()).unwrap_or(u64::MAX),
    );
    words.extend([5, 6, 7]);
    text.push_str(" and more");
    before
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
    println!("{:?}", logged());
    let tally: Tally = counted();
    let wide: u64 = counted();
    println!("counted: {} {wide}", tally.0);
    ticket();
    ticket();
    let (first, second): (Ticks, Ticks) = copied_count();
    let numbers: (u64, u64) = copied_count();
    println!("copied: {first:?} {second:?} {numbers:?}");
    log_in_the_island("first");
    log_in_the_island("second");
    println!("{:?}", logged());
    hold_in_the_island();
    println!("{:?}", logged());
    let level: Result<Level, String> = "7".parse();
    let bad = "seven".parse::<Level>();
    println!(
        "parsed: {level:?} {bad:?} {:?}",
        level.as_ref().map(|held| held.0 + 1)
    );
    println!("{:?}", logged());
    let (mut words, mut bytes, mut units, mut text) = roomy();
    println!(
        "{} {} {} {}",
        words.capacity(),
        bytes.capacity(),
        units.capacity(),
        text.capacity()
    );
    words.push(12);
    bytes.push(6);
    units.push(());
    text.push('!');
    println!(
        "{} {} {} {}",
        words.capacity(),
        bytes.capacity(),
        units.capacity(),
        text.capacity()
    );
    let mut given_words = Vec::with_capacity(17);
    given_words.push(1);
    let mut given_text = String::with_capacity(19);
    given_text.push_str("sent");
    let mut lent_words = Vec::with_capacity(3);
    lent_words.push(1);
    let mut lent_text = String::with_capacity(5);
    lent_text.push_str("lent");
    let before = grown(&mut lent_words, &mut lent_text);
    println!(
        "{:?} {before:?} {} {} {lent_words:?} {lent_text:?}",
        capacities(given_words, given_text),
        lent_words.capacity(),
        lent_text.capacity()
    );
    FIRST.with(|first| println!("made {}", first.0));
    made_in_the_island();
    THIRD.with(|third| println!("made {}", third.0));
}
