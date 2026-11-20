//! `File::lock`, `lock_shared`, `try_lock`, `try_lock_shared` and `unlock`: a lock belongs to the
//! open file it is taken through, so a second handle of the same file contends with the first
//! within one process, an exclusive lock with any other and a shared one only with an exclusive.

use std::fs::{self, File, TryLockError};
use std::path::PathBuf;

/// A file of this run's own, which no other run touches.
fn path() -> PathBuf {
    let path = std::env::temp_dir().join(format!("rydshift-locks-{}", std::process::id()));
    fs::write(&path, "locked").unwrap();
    path
}

/// What a try of a lock gives, without the error's message, which names the system's code.
fn tried(result: Result<(), TryLockError>) -> &'static str {
    match result {
        Ok(()) => "taken",
        Err(TryLockError::WouldBlock) => "would block",
        Err(TryLockError::Error(_)) => "error",
    }
}

pub fn exclusive() {
    let path = path();
    let first = File::open(&path).unwrap();
    let second = File::open(&path).unwrap();
    println!("{:?}", first.lock().is_ok());
    println!("{}", tried(second.try_lock()));
    println!("{}", tried(second.try_lock_shared()));
    println!("{:?}", first.unlock().is_ok());
    println!("{}", tried(second.try_lock()));
    println!("{:?}", second.unlock().is_ok());
    fs::remove_file(&path).unwrap();
}

pub fn shared() {
    let path = path();
    let first = File::open(&path).unwrap();
    let second = File::open(&path).unwrap();
    println!("{:?}", first.lock_shared().is_ok());
    println!("{}", tried(second.try_lock_shared()));
    println!("{}", tried(second.try_lock()));
    println!("{:?}", second.unlock().is_ok());
    println!("{}", tried(second.try_lock()));
    println!("{:?}", first.unlock().is_ok());
    println!("{}", tried(second.try_lock()));
    fs::remove_file(&path).unwrap();
}

/// A lock is let go of as the file is dropped, and taken again over one already held through the
/// same handle, which changes its kind.
pub fn dropped_and_changed() {
    let path = path();
    let holder = File::open(&path).unwrap();
    holder.lock().unwrap();
    holder.lock_shared().unwrap();
    let other = File::open(&path).unwrap();
    println!("{}", tried(other.try_lock_shared()));
    other.unlock().unwrap();
    drop(holder);
    println!("{}", tried(other.try_lock()));
    fs::remove_file(&path).unwrap();
}

pub fn main() {
    exclusive();
    shared();
    dropped_and_changed();
}
