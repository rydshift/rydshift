//! Covers: fixtures::unwind_safety, fixtures::atomics_one_thread, fixtures::sync_poisoning,
//! fixtures::sync_once.
//! What survives a panic and what one thread shares: `catch_unwind` of a closure that wrote
//! before panicking, the unwind-safety markers and `AssertUnwindSafe` as a value, made by
//! `map(AssertUnwindSafe)`, a future, a callable reached through `Deref` and `DerefMut` in generic
//! code, a field read and written and a pattern; every atomic operation with its orderings, and
//! the panics of an ordering an operation cannot take; locks poisoned by a guard dropped as a
//! panic unwinds, as destructors running then see them, and the errors they give; a `Once` run
//! once, poisoned by its closure, forced, waited on, and the panics of a poisoned one.

use std::fmt;
use std::future::{Future, ready};
use std::ops::{Deref, DerefMut};
use std::panic::{AssertUnwindSafe, RefUnwindSafe, UnwindSafe, catch_unwind};
use std::pin::Pin;
use std::sync::atomic::{
    AtomicBool, AtomicI8, AtomicI16, AtomicU8, AtomicU64, AtomicUsize, Ordering,
};
use std::sync::{Mutex, Once, OnceState, RwLock, TryLockError};
use std::task::{Context, Waker};

use crate::kit::Loud;

struct Marked(u8);

impl UnwindSafe for Marked {}
impl RefUnwindSafe for Marked {}

fn needs_unwind_safe<Value: UnwindSafe>(value: Value) -> Value {
    value
}

fn needs_ref_unwind_safe<Value: RefUnwindSafe>(value: &Value) -> &Value {
    value
}

fn call_deref<Wrapped: Deref<Target = Callable>, Callable: Fn(u8) -> u8>(
    wrapped: &Wrapped,
    input: u8,
) -> u8 {
    wrapped(input)
}

fn call_deref_mut<Wrapped: DerefMut<Target = Callable>, Callable: FnMut(u8) -> u8>(
    wrapped: &mut Wrapped,
    input: u8,
) -> u8 {
    wrapped(input)
}

fn plus_four(input: u8) -> u8 {
    input + 4
}

fn plus_five(input: u8) -> u8 {
    input + 5
}

fn unwind_safety() {
    let mut place = 1_u8;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        place = 7;
        panic!("caught after write");
    }));
    println!("caught {} place {place}", outcome.is_err());
    let mut held = 2_u8;
    let wrapped = AssertUnwindSafe(|| {
        held += 3;
        held
    });
    println!(
        "{:?} {held} {:?}",
        catch_unwind(wrapped).ok(),
        catch_unwind(AssertUnwindSafe(|| 17_u8)).ok()
    );
    let marked = needs_unwind_safe(Marked(4));
    let mut number = AssertUnwindSafe::<u16>::default();
    *number = 9;
    let mut text = AssertUnwindSafe(String::from("safe"));
    text.push_str(" wrapper");
    println!(
        "{} {number:?} {} {} {}",
        needs_ref_unwind_safe(&marked).0,
        *number,
        text.len(),
        text.0
    );
    let asserted: Vec<AssertUnwindSafe<u8>> = [4_u8, 5].into_iter().map(AssertUnwindSafe).collect();
    println!("asserted {asserted:?}");
    let mut future = AssertUnwindSafe(ready(13_u8));
    let mut context = Context::from_waker(Waker::noop());
    println!("{:?}", Pin::new(&mut future).poll(&mut context));
    let closure = AssertUnwindSafe(|input: u8| input + 2);
    let mut closure_mut = AssertUnwindSafe(|input: u8| input + 3);
    let function = AssertUnwindSafe(plus_four as fn(u8) -> u8);
    let mut function_mut = AssertUnwindSafe(plus_five as fn(u8) -> u8);
    println!(
        "{} {} {} {}",
        call_deref(&closure, 3),
        call_deref_mut(&mut closure_mut, 3),
        call_deref(&function, 3),
        call_deref_mut(&mut function_mut, 3)
    );
    let read_function: fn(u8) -> u8 = function.0;
    let closure_field = AssertUnwindSafe(|input: u8| input + 6);
    let read_closure: fn(u8) -> u8 = closure_field.0;
    println!(
        "{} {} {} {} {}",
        read_function(1),
        read_closure(1),
        (*function)(2),
        function.deref()(3),
        (closure.0)(4)
    );
    let mut changed = AssertUnwindSafe(plus_four as fn(u8) -> u8);
    let changed_place = &mut *changed;
    *changed_place = plus_five;
    let after_deref = changed(1);
    changed.0 = plus_four;
    let AssertUnwindSafe(inner) = AssertUnwindSafe(plus_five as fn(u8) -> u8);
    println!("{after_deref} {} {}", changed(1), inner(1));
    let marker = Loud("asserted owning closure");
    let mut owning = AssertUnwindSafe(move |input: u8| {
        println!("capture {}", marker.name());
        input + 7
    });
    println!(
        "{} {}",
        call_deref(&owning, 1),
        call_deref_mut(&mut owning, 2)
    );
}

static COUNTER: AtomicUsize = AtomicUsize::new(10);

#[expect(deprecated, reason = "fetch_update remains part of Rust's atomic API")]
fn atomics() {
    let byte = AtomicU8::new(u8::MAX);
    println!(
        "{} {} {} {}",
        byte.fetch_add(1, Ordering::Relaxed),
        byte.load(Ordering::Acquire),
        byte.fetch_sub(1, Ordering::SeqCst),
        byte.load(Ordering::Relaxed)
    );
    println!(
        "{} {:?} {:?}",
        byte.swap(0b1010, Ordering::Release),
        byte.compare_exchange(10, 7, Ordering::AcqRel, Ordering::Acquire),
        byte.compare_exchange_weak(10, 9, Ordering::Relaxed, Ordering::Relaxed)
    );
    println!(
        "{} {} {} {}",
        byte.fetch_and(6, Ordering::Relaxed),
        byte.fetch_or(8, Ordering::Relaxed),
        byte.fetch_xor(3, Ordering::Relaxed),
        byte.fetch_nand(15, Ordering::Relaxed)
    );
    let signed = AtomicI8::new(-5);
    let wide = AtomicU64::new(u64::MAX);
    println!(
        "{} {} {} {} {}",
        signed.fetch_max(-2, Ordering::Relaxed),
        signed.fetch_min(-9, Ordering::Relaxed),
        signed.load(Ordering::Relaxed),
        wide.fetch_add(1, Ordering::Relaxed),
        wide.load(Ordering::Relaxed)
    );
    let flag = AtomicBool::new(true);
    println!(
        "{} {} {} {} {}",
        flag.fetch_and(false, Ordering::Relaxed),
        flag.fetch_or(true, Ordering::Relaxed),
        flag.fetch_xor(true, Ordering::Relaxed),
        flag.fetch_nand(true, Ordering::Relaxed),
        flag.fetch_not(Ordering::Relaxed)
    );
    let mut updated = AtomicI16::new(4);
    println!(
        "{:?} {} {:?}",
        updated.fetch_update(Ordering::SeqCst, Ordering::Acquire, |value| Some(value + 2)),
        updated.update(Ordering::Relaxed, Ordering::Relaxed, |value| value * 2),
        updated.try_update(Ordering::Release, Ordering::Relaxed, |_| None)
    );
    *updated.get_mut() = 99;
    println!("{updated:?}");
    println!("{}", updated.into_inner());
    println!(
        "{} {}",
        COUNTER.fetch_add(5, Ordering::Relaxed),
        COUNTER.load(Ordering::SeqCst)
    );
    println!(
        "{} {} {:?}",
        AtomicU8::default().into_inner(),
        AtomicU8::from(12).into_inner(),
        Ordering::AcqRel
    );
}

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
            Err(error) => println!("err {error:?} {error}"),
        }
        match self.0.try_lock() {
            Ok(guard) => println!("try ok {}", *guard),
            Err(error) => println!("try err {error:?} {error} {}", try_lock_kind(&error)),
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
            Err(error) => println!("write err {error:?} {error}"),
        }
    }
}

/// A value whose `Debug` panics.
struct PanickyDebug;

impl fmt::Debug for PanickyDebug {
    fn fmt(&self, _formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        panic!("debug panics")
    }
}

/// Tells whether a mutex of a `PanickyDebug` is poisoned, from a destructor a panic runs.
struct DebugWitness<'a>(&'a Mutex<PanickyDebug>);

impl Drop for DebugWitness<'_> {
    fn drop(&mut self) {
        match self.0.lock() {
            Ok(_) => println!("debug clean"),
            Err(_) => println!("debug poisoned"),
        }
    }
}

fn locks() {
    println!("panicking {}", std::thread::panicking());
    let values = Mutex::new(vec![1, 2]);
    println!("{values:?}");
    {
        let _guard = values.lock().unwrap();
        match values.try_lock() {
            Ok(_) => println!("locked twice"),
            Err(error) => println!("{values:?} {error:?} {error} {}", try_lock_kind(&error)),
        }
    }
    println!("{:?}", values.into_inner());
    let lock = RwLock::new(5);
    {
        let _writer = lock.write().unwrap();
        println!("{lock:?}");
    }
    {
        let _reader = lock.read().unwrap();
        println!("{lock:?}");
    }
    println!("{lock:?}");
}

static STARTED: Once = Once::new();

fn told(state: &OnceState) {
    println!("{state:?} {}", state.is_poisoned());
}

fn once() {
    for by in ["first", "second"] {
        STARTED.call_once(|| println!("started by {by}"));
    }
    let once = Once::new();
    let unused = Loud("unused");
    once.call_once(|| println!("ran"));
    once.call_once(move || println!("never with {}", unused.name()));
    once.wait();
    println!(
        "{once:?} {} {}",
        once.is_completed(),
        Once::default().is_completed()
    );
    let poisoned = Once::new();
    let caught = catch_unwind(AssertUnwindSafe(|| {
        poisoned.call_once(|| panic!("in the closure"));
    }));
    println!(
        "caught {} completed {}",
        caught.is_err(),
        poisoned.is_completed()
    );
    poisoned.call_once_force(told);
    poisoned.wait_force();
    Once::new().call_once_force(told);
}

pub fn main() {
    unwind_safety();
    atomics();
    locks();
    once();
}

/// A poisoned `Once` refuses `call_once` at its caller, and drops the closure as it unwinds.
pub fn panic_case_once_poisoned() {
    let once = Once::new();
    let caught = catch_unwind(AssertUnwindSafe(|| {
        once.call_once(|| panic!("first"));
    }));
    println!("{}", caught.is_err());
    let refused = Loud("refused");
    once.call_once(move || println!("never with {}", refused.name()));
}

/// Waiting on a poisoned `Once` panics.
pub fn panic_case_once_wait_poisoned() {
    let once = Once::new();
    let caught = catch_unwind(AssertUnwindSafe(|| {
        once.call_once(|| panic!("first"));
    }));
    println!("{}", caught.is_err());
    once.wait();
}

pub fn panic_case_atomic_release_load() {
    AtomicU8::new(0).load(std::hint::black_box(Ordering::Release));
}

pub fn panic_case_atomic_acqrel_load() {
    AtomicU8::new(0).load(std::hint::black_box(Ordering::AcqRel));
}

pub fn panic_case_atomic_acquire_store() {
    AtomicU8::new(0).store(1, std::hint::black_box(Ordering::Acquire));
}

pub fn panic_case_atomic_acqrel_store() {
    AtomicU8::new(0).store(1, std::hint::black_box(Ordering::AcqRel));
}

pub fn panic_case_atomic_release_failure() {
    let _ = AtomicU8::new(0).compare_exchange(
        0,
        1,
        Ordering::Relaxed,
        std::hint::black_box(Ordering::Release),
    );
}

pub fn panic_case_atomic_acqrel_failure() {
    let _ = AtomicU8::new(0).compare_exchange(
        0,
        1,
        Ordering::Relaxed,
        std::hint::black_box(Ordering::AcqRel),
    );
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
    let mutex = Mutex::new(PanickyDebug);
    let _witness = DebugWitness(&mutex);
    let text = format!("{mutex:?}");
    println!("{text}");
}
