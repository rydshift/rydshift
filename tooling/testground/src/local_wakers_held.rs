//! Covers: fixtures::local_wakers.
//! Local wakers made of what an `Rc` shares through `LocalWake`, of a closure, of a function
//! pointer and of a table of functions the program writes, and contexts built with one and with
//! data of the program's, which a future reaches through `Context::ext`.

use std::cell::Cell;
use std::future::Future;
use std::pin::Pin;
use std::ptr;
use std::rc::Rc;
use std::task::{
    Context, ContextBuilder, LocalWake, LocalWaker, Poll, RawWaker, RawWakerVTable, Waker,
    local_waker_fn,
};

/// A `LocalWake` that writes only `wake`.
struct Chime {
    name: &'static str,
    rung: Cell<u32>,
}

impl Chime {
    fn new(name: &'static str) -> Rc<Chime> {
        Rc::new(Chime {
            name,
            rung: Cell::new(0),
        })
    }
}

impl LocalWake for Chime {
    fn wake(self: Rc<Self>) {
        self.rung.set(self.rung.get() + 1);
        println!(
            "{} chimes {}, shared by {}",
            self.name,
            self.rung.get(),
            Rc::strong_count(&self)
        );
    }
}

impl Drop for Chime {
    fn drop(&mut self) {
        println!("{} drops", self.name);
    }
}

/// A `LocalWake` that writes both.
struct Lantern(&'static str);

impl LocalWake for Lantern {
    fn wake(self: Rc<Self>) {
        println!("{} lit, shared by {}", self.0, Rc::strong_count(&self));
    }

    fn wake_by_ref(self: &Rc<Self>) {
        println!("{} flickers, shared by {}", self.0, Rc::strong_count(self));
    }
}

fn local_of<Woken: LocalWake + 'static>(woken: Rc<Woken>) -> LocalWaker {
    LocalWaker::from(woken)
}

fn woken<Woken: LocalWake>(woken: &Rc<Woken>) {
    woken.wake_by_ref();
    Rc::clone(woken).wake();
}

fn shared() {
    let chime = Chime::new("chime");
    let waker: LocalWaker = Rc::clone(&chime).into();
    println!("count {}", Rc::strong_count(&chime));
    waker.wake_by_ref();
    let copy = waker.clone();
    println!("count {}", Rc::strong_count(&chime));
    println!("same {}", copy.will_wake(&waker));
    println!(
        "other {}",
        copy.will_wake(&LocalWaker::from(Chime::new("elsewhere")))
    );
    copy.wake();
    drop(waker);
    println!("count {}", Rc::strong_count(&chime));
    drop(chime);

    let lantern = Rc::new(Lantern("lantern"));
    woken(&lantern);
    let waker = local_of(lantern);
    waker.wake_by_ref();
    waker.wake();

    let raw: RawWaker = Rc::new(Lantern("raw")).into();
    // SAFETY: the table is the one `From<Rc<W>>` makes for the `Rc` it holds.
    let waker = unsafe { LocalWaker::from_raw(raw) };
    waker.wake();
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
    let waker = local_waker_fn(move || println!("called with {}", held.0));
    waker.wake_by_ref();
    let copy = waker.clone();
    waker.wake();
    println!("one local waker left");
    drop(copy);

    let waker = LocalWaker::from_fn_ptr(pressed);
    waker.wake_by_ref();
    println!("data null {}", waker.data().is_null());
    println!("same {}", waker.clone().will_wake(&waker));
    waker.wake();
}

fn clone_logged(data: *const ()) -> RawWaker {
    println!("clone");
    RawWaker::new(data, &TABLE)
}

fn wake_logged(_: *const ()) {
    println!("wake");
}

fn wake_logged_by_ref(_: *const ()) {
    println!("wake by reference");
}

fn drop_logged(_: *const ()) {
    println!("drop");
}

static TABLE: RawWakerVTable =
    RawWakerVTable::new(clone_logged, wake_logged, wake_logged_by_ref, drop_logged);

fn raw() {
    // SAFETY: none of the table's functions reads the data it is given.
    let waker = unsafe { LocalWaker::new(ptr::null(), &TABLE) };
    waker.wake_by_ref();
    let copy = waker.clone();
    println!("same {}", copy.will_wake(&waker));
    println!("table {}", ptr::eq(waker.vtable(), &raw const TABLE));
    copy.wake();
    let mut slot = waker;
    slot.clone_from(LocalWaker::noop());
    println!("replaced");
    println!("noop {}", slot.will_wake(LocalWaker::noop()));
    LocalWaker::noop().wake_by_ref();
}

/// Ready at its second poll, waking its context's local waker at its first, and counting its
/// polls in the context's data where that is a count.
struct Counting(bool);

impl Future for Counting {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<u32> {
        match context.ext().downcast_mut::<u32>() {
            Some(polls) => *polls += 1,
            None => println!("no count"),
        }
        if self.0 {
            return Poll::Ready(
                context
                    .ext()
                    .downcast_ref::<u32>()
                    .copied()
                    .unwrap_or_default(),
            );
        }
        self.0 = true;
        context.local_waker().wake_by_ref();
        Poll::Pending
    }
}

fn contexts() {
    let chime = Chime::new("context");
    let local = LocalWaker::from(Rc::clone(&chime));
    let mut polls = 0_u32;
    let mut context = ContextBuilder::from_waker(Waker::noop())
        .local_waker(&local)
        .ext(&mut polls)
        .build();
    let mut future = Counting(false);
    println!("{:?}", Pin::new(&mut future).poll(&mut context));
    println!("{:?}", Pin::new(&mut future).poll(&mut context));
    println!("noop {}", context.waker().will_wake(Waker::noop()));
    println!("local {}", context.local_waker().will_wake(&local));
    // A context built from another keeps its local waker and its data.
    let mut inner = ContextBuilder::from(&mut context)
        .waker(Waker::noop())
        .build();
    println!("{:?}", Pin::new(&mut Counting(true)).poll(&mut inner));
    println!("inner local {}", inner.local_waker().will_wake(&local));
    println!("polls {polls}");
    println!("rung {}", chime.rung.get());

    // Of a waker alone, the local waker is the waker, and the data a `()` of the context's.
    let waker = Waker::from_fn_ptr(pressed);
    let mut plain = Context::from_waker(&waker);
    let viewed: &LocalWaker = waker.as_ref();
    println!("same {}", plain.local_waker().will_wake(viewed));
    println!("unit {}", plain.ext().is::<()>());
    println!("{:?}", Pin::new(&mut Counting(true)).poll(&mut plain));
    plain.local_waker().wake_by_ref();
    let mut text = String::from("data");
    let mut built = ContextBuilder::from_waker(&waker).ext(&mut text).build();
    if let Some(text) = built.ext().downcast_mut::<String>() {
        text.push_str(" changed");
    }
    println!("same {}", built.local_waker().will_wake(viewed));
    println!("{text}");
}

pub fn main() {
    shared();
    println!("--");
    called();
    println!("--");
    raw();
    println!("--");
    contexts();
}

/// A `LocalWake` that panics, called by the local waker that owns it.
struct Shattered(&'static str);

impl LocalWake for Shattered {
    fn wake(self: Rc<Self>) {
        panic!("{} cannot wake", self.0);
    }
}

impl Drop for Shattered {
    fn drop(&mut self) {
        println!("{} drops", self.0);
    }
}

pub fn panic_case_local_wake() {
    let waker = LocalWaker::from(Rc::new(Shattered("shattered")));
    let kept = waker.clone();
    println!("made");
    waker.wake();
    drop(kept);
}
