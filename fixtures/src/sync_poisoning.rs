//! Locks poisoned by a guard that drops as a panic unwinds, as the destructors that run while
//! it does see them, and the errors they give.

use std::fmt;
use std::sync::{Mutex, RwLock, TryLockError};

fn try_lock_kind<T>(error: &TryLockError<T>) -> &'static str {
    match error {
        TryLockError::Poisoned(poisoned) => {
            let _held = poisoned.get_ref();
            "poisoned"
        }
        TryLockError::WouldBlock => "blocked",
    }
}

/// Shows a mutex as a destructor a panic runs sees it.
struct Witness<'a>(&'a Mutex<i32>);

impl Drop for Witness<'_> {
    fn drop(&mut self) {
        println!("drop sees {} {:?}", std::thread::panicking(), self.0);
        match self.0.lock() {
            Ok(guard) => println!("ok {}", *guard),
            Err(error) => println!("err {:?} {}", error, error),
        }
        match self.0.try_lock() {
            Ok(guard) => println!("try ok {}", *guard),
            Err(error) => println!("try err {:?} {} {}", error, error, try_lock_kind(&error)),
        }
        println!("after {:?}", self.0);
    }
}

/// Takes a mutex's guard in a destructor a panic runs, which poisons nothing.
struct Locker<'a>(&'a Mutex<i32>);

impl Drop for Locker<'_> {
    fn drop(&mut self) {
        let guard = self.0.lock().unwrap();
        println!("locker sees {}", *guard);
        drop(guard);
        println!("locker leaves {:?}", self.0);
    }
}

/// Shows an `RwLock` as a destructor a panic runs sees it, then writes to it.
struct Reader<'a>(&'a RwLock<i32>);

impl Drop for Reader<'_> {
    fn drop(&mut self) {
        println!("reader sees {} {:?}", std::thread::panicking(), self.0);
        match self.0.write() {
            Ok(guard) => println!("write ok {}", *guard),
            Err(error) => println!("write err {:?} {}", error, error),
        }
    }
}

/// A value whose `Debug` panics.
struct Loud;

impl fmt::Debug for Loud {
    fn fmt(&self, _formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("loud")
    }
}

/// Tells whether a mutex of a `Loud` is poisoned, from a destructor a panic runs.
struct LoudWitness<'a>(&'a Mutex<Loud>);

impl Drop for LoudWitness<'_> {
    fn drop(&mut self) {
        match self.0.lock() {
            Ok(_) => println!("loud clean"),
            Err(_) => println!("loud poisoned"),
        }
    }
}

pub fn main() {
    println!("panicking {}", std::thread::panicking());
    let values = Mutex::new(vec![1, 2]);
    println!("{:?}", values);
    {
        let _guard = values.lock().unwrap();
        println!("{:?}", values);
        match values.try_lock() {
            Ok(_) => println!("locked twice"),
            Err(error) => println!("{:?} {} {}", error, error, try_lock_kind(&error)),
        }
    }
    println!("{:?}", values.into_inner());
    let lock = RwLock::new(5);
    {
        let _writer = lock.write().unwrap();
        println!("{:?}", lock);
    }
    {
        let _reader = lock.read().unwrap();
        println!("{:?}", lock);
    }
    println!("{:?}", lock);
}

pub fn panic_case_mutex_poisoned_while_unwinding() {
    let mutex = Mutex::new(4);
    let _witness = Witness(&mutex);
    let _guard = mutex.lock().unwrap();
    panic!("boom");
}

pub fn panic_case_guard_taken_while_unwinding() {
    let mutex = Mutex::new(1);
    let _witness = Witness(&mutex);
    let _locker = Locker(&mutex);
    panic!("boom");
}

pub fn panic_case_rwlock_poisoned_by_writer() {
    let lock = RwLock::new(7);
    let _reader = Reader(&lock);
    let _writer = lock.write().unwrap();
    panic!("boom");
}

pub fn panic_case_rwlock_never_poisoned_by_reader() {
    let lock = RwLock::new(3);
    let _reader = Reader(&lock);
    let _read = lock.read().unwrap();
    panic!("boom");
}

pub fn panic_case_mutex_poisoned_by_debug() {
    let mutex = Mutex::new(Loud);
    let _witness = LoudWitness(&mutex);
    let text = format!("{:?}", mutex);
    println!("{}", text);
}
