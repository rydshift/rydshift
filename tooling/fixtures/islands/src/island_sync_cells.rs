//! Atomics, once cells and locks an island function takes, by value and behind a shared borrow:
//! what either side changes the other sees, also while the program holds a lock as it lends it or
//! changes the cell from a callback; a lock poisoned on either side stays poisoned; one lent by
//! two threads at once; and each kind given back.

use std::cell::OnceCell;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

pub trait Visit {
    fn visit(&self, count: &AtomicUsize, log: &Mutex<Vec<String>>, name: &OnceCell<String>);
}

pub struct Visitor(usize);

impl Visit for Visitor {
    fn visit(&self, count: &AtomicUsize, log: &Mutex<Vec<String>>, name: &OnceCell<String>) {
        count.fetch_add(self.0, Ordering::SeqCst);
        if let Ok(mut held) = log.lock() {
            held.push(format!("visited at {}", count.load(Ordering::SeqCst)));
        }
        let made = name.get_or_init(|| String::from("from the program"));
        println!("the name is {made}");
    }
}

#[derive(Debug)]
pub struct Shared {
    hits: AtomicU8,
    ready: AtomicBool,
    table: RwLock<Vec<i32>>,
}

pub fn counted(count: AtomicI64) -> AtomicI64 {
    set_aside!();
    count.fetch_sub(5, Ordering::SeqCst);
    count
}

pub fn bumped(count: &AtomicUsize) -> usize {
    set_aside!();
    let before = count.fetch_add(3, Ordering::SeqCst);
    count.store(count.load(Ordering::SeqCst) * 2, Ordering::SeqCst);
    let swapped = count.compare_exchange(1, 9, Ordering::SeqCst, Ordering::SeqCst);
    println!("island swap: {swapped:?}");
    before
}

pub fn added(count: &AtomicUsize) -> usize {
    set_aside!();
    count.fetch_add(1, Ordering::SeqCst)
}

pub fn flipped(flag: &AtomicBool) -> bool {
    set_aside!();
    flag.fetch_xor(true, Ordering::SeqCst)
}

pub fn named(name: &OnceCell<String>, wanted: &str) -> Result<(), String> {
    set_aside!();
    name.set(wanted.to_owned())
}

pub fn first(name: &OnceLock<Vec<u8>>) -> usize {
    set_aside!();
    name.get_or_init(|| vec![1, 2, 3]).len()
}

pub fn once_moved(name: OnceCell<String>) -> OnceCell<String> {
    set_aside!();
    let _ = name.set(String::from("set in the island"));
    name
}

pub fn appended(log: &Mutex<Vec<String>>, line: &str) {
    set_aside!();
    // Waits for a thread that holds it, so what two threads append is all there.
    if let Ok(mut held) = log.lock() {
        held.push(line.to_owned());
    }
}

pub fn logged(log: &Mutex<Vec<String>>, line: &str) -> usize {
    set_aside!();
    match log.try_lock() {
        Ok(mut held) => {
            held.push(line.to_owned());
            held.len()
        }
        Err(error) => {
            println!("island could not lock: {error}");
            0
        }
    }
}

pub fn poisoned_inside(log: &Mutex<Vec<String>>) -> bool {
    set_aside!();
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut held = log
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        held.push(String::from("before the panic"));
        panic!("poisoning the log");
    }));
    caught.is_err() && log.is_poisoned()
}

pub fn cleared(log: &Mutex<Vec<String>>) -> bool {
    set_aside!();
    log.clear_poison();
    log.is_poisoned()
}

pub fn read_table(shared: &Shared) -> i32 {
    set_aside!();
    shared.hits.fetch_add(1, Ordering::SeqCst);
    shared.ready.store(true, Ordering::SeqCst);
    let sum = shared.table.read().map_or(-1, |table| table.iter().sum());
    if let Ok(mut table) = shared.table.try_write() {
        table.push(sum);
    }
    sum
}

pub fn visited<Visiting: Visit>(
    visiting: &Visiting,
    count: &AtomicUsize,
    log: &Mutex<Vec<String>>,
    name: &OnceCell<String>,
) -> usize {
    set_aside!();
    count.fetch_add(100, Ordering::SeqCst);
    if let Ok(mut held) = log.lock() {
        held.push(String::from("island first"));
    }
    visiting.visit(count, log, name);
    if let Ok(mut held) = log.lock() {
        held.push(String::from("island after"));
    }
    let _ = name.set(String::from("from the island"));
    count.load(Ordering::SeqCst)
}

pub fn locked_moved(log: Mutex<u32>) -> Mutex<u32> {
    set_aside!();
    if let Ok(mut held) = log.lock() {
        *held += 1;
    }
    log
}

pub fn made() -> (AtomicU8, OnceLock<String>, RwLock<Vec<u8>>) {
    set_aside!();
    let lock = OnceLock::new();
    let _ = lock.set(String::from("made"));
    (AtomicU8::new(7), lock, RwLock::new(vec![4, 5]))
}

fn atomics() {
    let moved = counted(AtomicI64::new(2));
    println!("counted: {}", moved.load(Ordering::SeqCst));
    let count = AtomicUsize::new(4);
    let before = bumped(&count);
    println!("bumped: {before} {}", count.load(Ordering::SeqCst));
    count.store(1, Ordering::SeqCst);
    println!(
        "bumped again: {} {}",
        bumped(&count),
        count.load(Ordering::SeqCst)
    );
    let flag = AtomicBool::new(false);
    println!(
        "flipped: {} {}",
        flipped(&flag),
        flag.load(Ordering::SeqCst)
    );
}

fn once_cells() {
    let name = OnceCell::new();
    println!(
        "named: {:?} {:?}",
        named(&name, "first"),
        named(&name, "second")
    );
    println!("name: {:?}", name.get());
    let lock = OnceLock::new();
    println!("first: {} {:?}", first(&lock), lock.get());
    let set = OnceLock::from(vec![9]);
    println!("first of set: {} {:?}", first(&set), set.get());
    println!("once moved: {:?}", once_moved(OnceCell::new()).get());
    let full = OnceCell::from(String::from("full"));
    println!("once moved full: {:?}", once_moved(full).get());
}

fn locks() {
    let log = Mutex::new(vec![String::from("start")]);
    println!("logged: {}", logged(&log, "one"));
    {
        let held = log.lock();
        println!("held: {}", held.is_ok());
        println!("logged while held: {}", logged(&log, "two"));
    }
    println!(
        "logged: {} {:?}",
        logged(&log, "three"),
        log.lock().map(|held| held.clone())
    );
    println!(
        "poisoned inside: {} {}",
        poisoned_inside(&log),
        log.is_poisoned()
    );
    println!("cleared: {} {}", cleared(&log), log.is_poisoned());
    let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _held = log.lock();
        panic!("poisoning in the program");
    }));
    println!("caught: {} {}", caught.is_err(), log.is_poisoned());
    println!("logged when poisoned: {}", logged(&log, "four"));
    let moved = locked_moved(Mutex::new(1));
    println!("locked moved: {:?}", moved.lock().map(|held| *held));
    let shared = Shared {
        hits: AtomicU8::new(0),
        ready: AtomicBool::new(false),
        table: RwLock::new(vec![1, 2, 3]),
    };
    println!("read table: {} {shared:?}", read_table(&shared));
    {
        let reading = shared.table.read();
        println!("reading: {:?}", reading.map(|table| table.len()));
        println!("read while read: {} {shared:?}", read_table(&shared));
    }
}

fn callbacks() {
    let count = AtomicUsize::new(1);
    let log = Mutex::new(Vec::new());
    let name = OnceCell::new();
    let total = visited(&Visitor(10), &count, &log, &name);
    println!(
        "visited: {total} {} {:?} {:?}",
        count.load(Ordering::SeqCst),
        log,
        name
    );
}

/// Two threads lend the same atomic and lock at once, each call reaching them while the other's runs.
fn threads() {
    let log = Mutex::new(Vec::new());
    let count = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..2 {
            scope.spawn(|| {
                for _ in 0..50 {
                    added(&count);
                    appended(&log, "line");
                }
            });
        }
    });
    let lines = log.lock().map_or(0, |held| held.len());
    println!("threads: {} {lines}", count.load(Ordering::SeqCst));
}

fn given_back() {
    let (atomic, lock, table) = made();
    println!(
        "made: {} {:?} {:?}",
        atomic.load(Ordering::SeqCst),
        lock.get(),
        table.read().map(|held| held.clone())
    );
}

pub fn main() {
    atomics();
    once_cells();
    locks();
    callbacks();
    threads();
    given_back();
}
