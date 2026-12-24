//! A run of borrowed text lent to island functions that read where it lies: lent from two threads
//! at once, and lent again while the island keeps a borrow of it past the call that lent it, the
//! island reads one run where the program has it, each text where the run's does, as Rust's do.
//! An empty text lies in no allocation, so the call's own copy of it is what the run borrows.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// How many calls of `met_at` have begun.
static ARRIVED: AtomicUsize = AtomicUsize::new(0);

/// Where `names` lies, then where each of its texts does.
fn addresses(names: &[&str]) -> Vec<usize> {
    std::iter::once(names.as_ptr() as usize)
        .chain(names.iter().map(|name| name.as_ptr() as usize))
        .collect()
}

/// Where `names` lies, read once the call it is paired with has begun too, so two threads hold
/// their lends of it at once; and whether that call began before the wait gave up.
pub fn met_at(names: &[&str]) -> (bool, Vec<usize>) {
    set_aside!();
    let ticket = ARRIVED.fetch_add(1, Ordering::SeqCst);
    let pair = ticket / 2 * 2 + 2;
    let began = Instant::now();
    while ARRIVED.load(Ordering::SeqCst) < pair && began.elapsed() < Duration::from_secs(20) {
        thread::yield_now();
    }
    (ARRIVED.load(Ordering::SeqCst) >= pair, addresses(names))
}

/// What two threads that lend `names` at once each read of it.
fn at_once(names: &[&str]) -> ((bool, Vec<usize>), (bool, Vec<usize>)) {
    thread::scope(|scope| {
        let first = scope.spawn(|| met_at(names));
        let second = scope.spawn(|| met_at(names));
        (first.join().unwrap(), second.join().unwrap())
    })
}

/// Names it borrows past the call that lent them, and where the run of them started.
pub struct Roster<'names> {
    names: &'names [&'names str],
    start: *const &'names str,
}

impl<'names> Roster<'names> {
    pub fn of(names: &'names [&'names str]) -> Roster<'names> {
        set_aside!();
        Roster {
            names,
            start: names.as_ptr(),
        }
    }

    /// Whether `names` is the run the roster borrows and starts where it started, and whether
    /// each of its texts lies where the roster's does.
    #[expect(
        clippy::ptr_eq,
        reason = "the fixture compares the addresses as the numbers the island reads"
    )]
    pub fn is_at(&self, names: &[&str]) -> (bool, bool, Vec<bool>) {
        set_aside!();
        let kept = addresses(self.names);
        let lent = addresses(names);
        let texts = kept
            .iter()
            .zip(&lent)
            .skip(1)
            .map(|(kept, lent)| kept == lent);
        (
            kept.first() == lent.first() && self.names.len() == names.len(),
            self.start as usize == names.as_ptr() as usize,
            texts.collect(),
        )
    }
}

#[expect(
    clippy::drop_non_drop,
    reason = "the fixture ends what the island holds at an explicit drop, where its output says it ends"
)]
pub fn main() {
    let owned = String::from("third");
    let names = vec!["first", "", owned.as_str()];
    let (first, second) = at_once(&names);
    println!("met: {} {}", first.0, second.0);
    println!("one run: {} of {}", first.1 == second.1, first.1.len());
    let roster = Roster::of(&names);
    println!("kept: {:?}", roster.is_at(&names));
    println!("kept again: {:?}", roster.is_at(&names));
    let (first, second) = at_once(&names);
    println!(
        "while kept: {} {}",
        first.1 == second.1,
        first.0 && second.0
    );
    println!("kept still: {:?}", roster.is_at(&names));
    drop(roster);
    println!("after: {:?}", Roster::of(&names).is_at(&names));
    println!("{names:?}");
}
