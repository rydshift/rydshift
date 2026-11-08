//! Covers: fixtures_threads::threads_local_drops, fixtures_threads::threads_derived_witnesses,
//! fixtures_threads::threads_poisoned_futures.
//! What a thread keeps and leaves: `thread_local!` values with destructors, which each thread
//! drops as it exits, the last made first, before its join returns, and the main thread once the
//! entry returns or panics, a destructor reading a key already dropped and making one not made
//! yet; standard impls of what threads share handed through generic bounds (a condition
//! variable's `Default`, a guard's `Deref`, a send error's derives); and a future polled again
//! after its body panicked, each poll on a thread of its own, which panics as poisoned.

use std::cell::RefCell;
use std::fmt::Debug;
use std::future::Future;
use std::ops::Deref;
use std::panic;
use std::pin::Pin;
use std::sync::{Condvar, Mutex, RwLock, mpsc};
use std::task::{Context, Poll, Waker};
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
        let gone = GONE.try_with(|_| "alive");
        println!("drop early, gone {gone:?}");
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
        println!("drop late, early {:?}", EARLY.try_with(|_| "alive"));
    }
}

thread_local! {
    #[expect(clippy::missing_const_for_thread_local, reason = "the value is made the first time the thread reads it")]
    static FIRST: RefCell<Noisy> = RefCell::new(Noisy("first"));
    #[expect(clippy::missing_const_for_thread_local, reason = "the value is made the first time the thread reads it")]
    static OTHER: RefCell<Noisy> = RefCell::new(Noisy("other"));
    #[expect(clippy::missing_const_for_thread_local, reason = "the value is made the first time the thread reads it")]
    static EARLY: Early = Early;
    #[expect(clippy::missing_const_for_thread_local, reason = "the value is made the first time the thread reads it")]
    static GONE: Gone = Gone;
    static LATE: Late = {
        println!("  making late");
        Late
    };
}

fn locals() {
    FIRST.with(|first| println!("made {}", first.borrow().0));
    OTHER.with(|other| println!("made {}", other.borrow().0));
    let handle = thread::spawn(|| {
        OTHER.with(|other| println!("thread made {}", other.borrow().0));
        FIRST.with(|first| println!("thread made {}", first.borrow().0));
        EARLY.with(|_| println!("thread made early"));
        GONE.with(|_| println!("thread made gone"));
        7
    });
    println!("joined {}", handle.join().unwrap());
    let made = thread::scope(|scope| {
        let handle = scope.spawn(|| {
            let replaced = FIRST.replace(Noisy("replacing"));
            println!("scoped thread replaced {}", replaced.0);
            drop(replaced);
            1
        });
        handle.join().unwrap()
    });
    println!("scope gave {made}");
    EARLY.with(|_| println!("main made early"));
    GONE.with(|_| println!("main made gone"));
}

fn read<T: Deref<Target = i32>>(guard: T) -> i32 {
    *guard + 1
}

fn made<T: Default>() -> T {
    T::default()
}

fn cloned<T: Clone>(value: &T) -> T {
    value.clone()
}

fn copied<T: Copy>(value: T) -> T {
    value
}

fn equal<T: PartialEq>(left: &T, right: &T) -> bool {
    left == right
}

fn shown<T: Debug>(value: T) -> String {
    format!("{value:?}")
}

fn witnesses() {
    let condvar: Condvar = made();
    println!("condvar {condvar:?}");
    let (sender, receiver) = mpsc::channel::<i32>();
    drop(receiver);
    if let Err(error) = sender.send(3) {
        let again = cloned(&error);
        println!(
            "send error {} {} {}",
            equal(&error, &again),
            shown(copied(again)),
            equal(&copied(error), &error)
        );
    }
    let (bounded, receiver) = mpsc::sync_channel::<u8>(0);
    if let Err(error) = bounded.try_send(1) {
        let again = cloned(&error);
        println!("try send error {} {}", equal(&error, &again), shown(again));
    }
    drop(receiver);
    let lock = Mutex::new(1);
    let shared = RwLock::new(2);
    println!(
        "{} {}",
        read(lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner())),
        read(
            shared
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        )
    );
    println!(
        "{}",
        read(
            shared
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
        )
    );
}

/// A future another thread polls.
type Shared = Pin<Box<dyn Future<Output = u32> + Send>>;

fn described(joined: thread::Result<Poll<u32>>) -> String {
    match joined {
        Ok(Poll::Ready(value)) => format!("ready with {value}"),
        Ok(Poll::Pending) => "pending".to_owned(),
        Err(payload) => match payload.downcast_ref::<&str>() {
            Some(message) => format!("panicked with the literal {message}"),
            None => payload.downcast_ref::<String>().map_or_else(
                || "panicked with no text".to_owned(),
                |message| format!("panicked with the string {message}"),
            ),
        },
    }
}

async fn failing(held: Noisy) -> u32 {
    let local = Noisy("local of the async fn");
    println!("polled with {} and {}", held.0, local.0);
    panic!("the async fn panicked");
}

fn block_failure() -> u32 {
    panic!("the async block panicked");
}

/// A future that panics on its first poll, polled three times, each on a thread of its own,
/// then dropped, with a hook that reports nothing.
fn poisoned(mut future: Shared) {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    for attempt in ["first", "second", "third"] {
        let joined = thread::scope(|scope| {
            scope
                .spawn(|| {
                    future
                        .as_mut()
                        .poll(&mut Context::from_waker(Waker::noop()))
                })
                .join()
        });
        println!("{attempt} poll: {}", described(joined));
    }
    drop(future);
    println!("after dropping the poisoned future");
    panic::set_hook(previous);
}

pub fn main() {
    locals();
    witnesses();
    poisoned(Box::pin(failing(Noisy("argument of the async fn"))));
    let captured = Noisy("capture of the async block");
    poisoned(Box::pin(async move {
        let local = Noisy("local of the async block");
        println!("polled with {} and {}", captured.0, local.0);
        block_failure()
    }));
    println!("main ends");
}

pub fn panic_case_after_a_local() {
    thread::spawn(|| FIRST.with(|first| println!("thread made {}", first.borrow().0)))
        .join()
        .unwrap();
    FIRST.with(|first| println!("made {}", first.borrow().0));
    panic!("the entry panics with first made");
}
