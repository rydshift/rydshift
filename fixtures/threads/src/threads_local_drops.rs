//! `thread_local!` values with destructors: each thread drops its own as it exits, the last it
//! made first, a join waiting for them, and the main thread's once the entry has returned or
//! panicked. A destructor may make another value, which is then dropped too, and a key whose
//! value is dropped, or being dropped, gives no value.

use std::cell::RefCell;
use std::thread;

/// A value that says when it is dropped, and whether `OTHER` still gives a value then.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
        let other = OTHER.try_with(|other| other.borrow().0).is_ok();
        println!("  other during drop of {}: {other:?}", self.0);
    }
}

/// Made before `GONE`, so dropped after it: its drop reads `GONE`, and makes `LATE`.
struct Early;

impl Drop for Early {
    fn drop(&mut self) {
        println!("drop early");
        let gone = GONE.try_with(|_| "alive");
        println!("  gone in the drop of early: {gone:?}");
        if let Err(error) = gone {
            println!("  {error}");
        }
        LATE.with(|_| println!("  late made in the drop of early"));
    }
}

struct Gone;

impl Drop for Gone {
    fn drop(&mut self) {
        println!("drop gone");
    }
}

/// Made by the drop of `Early`, and dropped once that drop ends.
struct Late;

impl Drop for Late {
    fn drop(&mut self) {
        println!("drop late");
        let early = EARLY.try_with(|_| "alive");
        println!("  early in the drop of late: {early:?}");
    }
}

thread_local! {
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static FIRST: RefCell<Noisy> = RefCell::new(Noisy("first"));
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static OTHER: RefCell<Noisy> = RefCell::new(Noisy("other"));
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static EARLY: Early = Early;
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static GONE: Gone = Gone;
    static LATE: Late = {
        println!("  making late");
        Late
    };
}

/// A thread drops its values as it exits, before its join returns; the main thread drops its
/// own once the entry returns.
pub fn main() {
    FIRST.with(|first| println!("made {}", first.borrow().0));
    OTHER.with(|other| println!("made {}", other.borrow().0));
    let handle = thread::spawn(|| {
        OTHER.with(|other| println!("thread made {}", other.borrow().0));
        FIRST.with(|first| println!("thread made {}", first.borrow().0));
        println!("thread body ends");
        7
    });
    println!("joined {}", handle.join().unwrap());
    println!("main ends");
}

/// A destructor that reads a key already dropped, and one that makes a key not made yet, on a
/// thread and on the main thread.
pub fn reached_in_drops() {
    let handle = thread::spawn(|| {
        EARLY.with(|_| println!("thread made early"));
        GONE.with(|_| println!("thread made gone"));
    });
    handle.join().unwrap();
    println!("thread joined");
    EARLY.with(|_| println!("main made early"));
    GONE.with(|_| println!("main made gone"));
}

/// A scoped thread drops its values before its join returns, the one it replaced as the program
/// drops it.
pub fn scoped() {
    let made = thread::scope(|scope| {
        let handle = scope.spawn(|| {
            FIRST.with(|first| println!("scoped thread made {}", first.borrow().0));
            let replaced = FIRST.replace(Noisy("replacing"));
            println!("scoped thread replaced {}", replaced.0);
            drop(replaced);
            1
        });
        let made = handle.join().unwrap();
        println!("scoped thread joined");
        made
    });
    println!("scope gave {made}");
}

/// The main thread's values are dropped once the entry's panic has ended it.
pub fn panic_case_after_a_local() {
    thread::spawn(|| FIRST.with(|first| println!("thread made {}", first.borrow().0)))
        .join()
        .unwrap();
    FIRST.with(|first| println!("made {}", first.borrow().0));
    panic!("the entry panics with first made");
}
