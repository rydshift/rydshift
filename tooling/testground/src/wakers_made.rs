//! Covers: fixtures::wakers.
//! Wakers made of what an `Arc` shares through `Wake`, of a closure, of a function pointer, and
//! of a table of functions the program writes: who is woken, whether what wakes is moved or
//! lent, what is dropped when, and when one waker wakes what another does.

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Wake, Waker, waker_fn};

/// A `Wake` that writes only `wake`.
struct Bell {
    name: &'static str,
    rung: AtomicUsize,
}

impl Bell {
    fn new(name: &'static str) -> Arc<Bell> {
        Arc::new(Bell {
            name,
            rung: AtomicUsize::new(0),
        })
    }
}

impl Wake for Bell {
    fn wake(self: Arc<Self>) {
        let rung = self.rung.fetch_add(1, Ordering::SeqCst);
        println!(
            "{} rings {rung}, shared by {}",
            self.name,
            Arc::strong_count(&self)
        );
    }
}

impl Drop for Bell {
    fn drop(&mut self) {
        println!("{} drops", self.name);
    }
}

/// A `Wake` that writes both.
struct Lamp(&'static str);

impl Wake for Lamp {
    fn wake(self: Arc<Self>) {
        println!("{} on, shared by {}", self.0, Arc::strong_count(&self));
    }

    fn wake_by_ref(self: &Arc<Self>) {
        println!("{} blinks, shared by {}", self.0, Arc::strong_count(self));
    }
}

fn waker_of<Woken: Wake + Send + Sync + 'static>(woken: Arc<Woken>) -> Waker {
    Waker::from(woken)
}

fn woken<Woken: Wake>(woken: &Arc<Woken>) {
    woken.wake_by_ref();
    Arc::clone(woken).wake();
}

/// Ready at its second poll, waking at its first.
struct Twice(bool);

impl Future for Twice {
    type Output = u8;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<u8> {
        if self.0 {
            return Poll::Ready(7);
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

fn shared() {
    let bell = Bell::new("bell");
    let waker: Waker = Arc::clone(&bell).into();
    println!("count {}", Arc::strong_count(&bell));
    waker.wake_by_ref();
    let copy = waker.clone();
    println!("count {}", Arc::strong_count(&bell));
    println!("same {}", copy.will_wake(&copy.clone()));
    println!(
        "other {}",
        copy.will_wake(&Waker::from(Bell::new("elsewhere")))
    );
    copy.wake();
    drop(waker);
    println!("count {}", Arc::strong_count(&bell));
    drop(bell);

    let lamp = Arc::new(Lamp("lamp"));
    woken(&lamp);
    let waker = waker_of(lamp);
    waker.wake_by_ref();
    waker.wake();

    let bell = Bell::new("polled");
    let waker = waker_of(Arc::clone(&bell));
    let mut context = Context::from_waker(&waker);
    let mut future = Twice(false);
    println!("{:?}", Pin::new(&mut future).poll(&mut context));
    println!("{:?}", Pin::new(&mut future).poll(&mut context));
    println!("rung {}", bell.rung.load(Ordering::SeqCst));
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("{} drops", self.0);
    }
}

fn pressed() {
    println!("pressed");
}

fn called() {
    let held = Noisy("held by the closure");
    let waker = waker_fn(move || println!("called with {}", held.0));
    waker.wake_by_ref();
    let copy = waker.clone();
    waker.wake();
    println!("one waker left");
    drop(copy);

    let waker = Waker::from_fn_ptr(pressed);
    waker.wake_by_ref();
    println!("data null {}", waker.data().is_null());
    println!("same {}", waker.clone().will_wake(&waker));
    waker.wake();
}

static CLONED: AtomicUsize = AtomicUsize::new(0);

fn clone_counted(data: *const ()) -> RawWaker {
    let made = CLONED.fetch_add(1, Ordering::SeqCst);
    println!("clone {made}");
    RawWaker::new(data, &TABLE)
}

fn wake_counted(_: *const ()) {
    println!("wake");
}

fn wake_counted_by_ref(_: *const ()) {
    println!("wake by reference");
}

fn drop_counted(_: *const ()) {
    println!("drop");
}

static TABLE: RawWakerVTable = RawWakerVTable::new(
    clone_counted,
    wake_counted,
    wake_counted_by_ref,
    drop_counted,
);

static OTHER_TABLE: RawWakerVTable = RawWakerVTable::new(
    |data| RawWaker::new(data, &OTHER_TABLE),
    |_| println!("the other wakes"),
    |_| println!("the other wakes by reference"),
    |_| println!("the other drops"),
);

fn raw() {
    let raw = RawWaker::new(std::ptr::null(), &TABLE);
    println!("equal {}", raw == RawWaker::new(std::ptr::null(), &TABLE));
    // SAFETY: none of the table's functions reads the data it is given.
    let waker = unsafe { Waker::from_raw(raw) };
    waker.wake_by_ref();
    let copy = waker.clone();
    println!("same {}", copy.will_wake(&waker));
    println!("null {}", waker.data().is_null());
    println!("table {}", std::ptr::eq(waker.vtable(), &raw const TABLE));
    copy.wake();
    // SAFETY: as above.
    let other = unsafe { Waker::new(std::ptr::null(), &OTHER_TABLE) };
    println!("other {}", other.will_wake(&waker));
    let cloned = other.clone();
    cloned.wake();
    drop(other);
    let mut slot = waker;
    slot.clone_from(Waker::noop());
    println!("replaced");
    println!("noop {}", slot.will_wake(Waker::noop()));
}

pub fn main() {
    shared();
    println!("--");
    called();
    println!("--");
    raw();
}

/// A `Wake` that panics, called by the waker that owns it.
struct Broken(&'static str);

impl Wake for Broken {
    fn wake(self: Arc<Self>) {
        panic!("{} cannot wake", self.0);
    }
}

impl Drop for Broken {
    fn drop(&mut self) {
        println!("{} drops", self.0);
    }
}

pub fn panic_case_wake() {
    let waker = Waker::from(Arc::new(Broken("broken")));
    let kept = waker.clone();
    println!("made");
    waker.wake();
    drop(kept);
}
