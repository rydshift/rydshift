//! Covers: fixtures::closure_crossings.
//! Closures as values through generic code: closures it returns or holds in an option, a tuple or
//! an array, or beside a name; copies of a `Copy` closure, each with its own state, through
//! generic code and in structs and enums; unsized cells and closures behind `Rc`, `Weak` and
//! `RefCell`; futures behind an `Rc`, a cell or a box as `dyn Future`; and closures a `Cow`
//! borrows or owns.

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::cmp::Reverse;
use std::future::Future;
use std::pin::Pin;
use std::rc::{Rc, Weak};
use std::task::{Context, Poll, Waker};

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn named_pair<F: Fn() -> &'static str>(step: F) -> (F, &'static str) {
    (step, "pair")
}

fn named() {
    let (named, label) = named_pair(|| "named");
    println!("{} {label}", named());
}

fn twice<F: Fn(i32) -> i32>(step: F) -> impl Fn(i32) -> i32 {
    move |value| step(step(value))
}

fn compose<F: Fn(i32) -> i32, G: Fn(i32) -> i32>(first: F, second: G) -> impl Fn(i32) -> i32 {
    move |value| second(first(value))
}

fn hold<F: Fn(i32) -> i32>(step: F) -> Option<F> {
    Some(step)
}

fn pair<F: FnMut() -> i32>(step: F, count: i32) -> (F, i32) {
    (step, count)
}

fn sum_all<F: Fn(i32) -> i32>(steps: [F; 2], start: i32) -> i32 {
    let [first, second] = steps;
    first(start) + second(start)
}

fn maybe_call<F: Fn(i32) -> i32>(step: (Option<F>, i32)) -> i32 {
    match step {
        (Some(step), value) => step(value),
        (None, value) => value,
    }
}

fn call_ref<F: Fn(i32) -> i32>(step: &F, value: i32) -> i32 {
    step(value)
}

fn call_both<F: Fn(i32) -> i32>(step: F) -> i32 {
    step(1) + step(2)
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "generic code is handed a borrow of a borrow of a closure"
)]
fn crossings() {
    let offset = 10;
    let composed = compose(move |value| value + offset, |value| value * 3);
    println!(
        "{} {} {}",
        twice(|value| value + 1)(3),
        twice(twice(|value| value * 2))(1),
        composed(2)
    );
    if let Some(doubled) = hold(|value| value * 2) {
        println!("held {}", doubled(5));
    }
    let mut count = 0;
    let (mut counter, seed) = pair(
        move || {
            count += 1;
            count
        },
        7,
    );
    println!("pair {} {} {seed}", counter(), counter());
    let base = 5;
    let add = move |value| value + base;
    println!(
        "{} {} {}",
        sum_all([|value| value + 1, |value| value + 2], 10),
        sum_all([add; 2], 1),
        maybe_call((Some(|value| value - 1), 4))
    );
    println!(
        "{} {} {}",
        maybe_call::<fn(i32) -> i32>((None, 4)),
        call_ref(&add, 4),
        call_both(&&add)
    );
}

#[derive(Clone, Copy)]
struct Counted<F> {
    step: F,
    label: &'static str,
}

#[derive(Clone, Copy)]
enum Either<F> {
    Step(F),
    Nothing,
}

fn dup<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

fn copied_twice<T: Copy>(value: Option<T>) -> [Option<T>; 2] {
    [value, value]
}

fn copies() {
    let mut count = 0;
    let step = move || {
        count += 1;
        count
    };
    let held = (step, 1);
    let (mut first, _) = held;
    let (mut second, _) = held;
    let [mut left, mut right] = [step; 2];
    println!(
        "{} {} {} | {} {} {}",
        first(),
        first(),
        second(),
        left(),
        left(),
        right()
    );
    let option = Some(step);
    let mut copied = option;
    if let (Some(mut one), Some(mut other)) = (option, copied.take()) {
        println!("option {} {} {}", one(), one(), other());
    }
    let counted = Counted {
        step,
        label: "counted",
    };
    let mut again = counted;
    let (mut counted_one, mut counted_two) = dup(counted);
    println!(
        "{} {} {} {} {}",
        counted.label,
        (again.step)(),
        (again.step)(),
        (counted_one.step)(),
        (counted_two.step)()
    );
    let (Reverse(mut reversed_one), Reverse(mut reversed_two)) = dup(Reverse(step));
    let (mut one, mut two) = dup(step);
    println!(
        "{} {} {} | {} {} {}",
        reversed_one(),
        reversed_one(),
        reversed_two(),
        one(),
        one(),
        two()
    );
    if let [Some(mut first_step), Some(mut second_step)] = copied_twice(Some(step)) {
        println!(
            "generic option {} {} {}",
            first_step(),
            first_step(),
            second_step()
        );
    }
    let either = Either::Step(step);
    let kept = either;
    for value in [either, kept, Either::Nothing] {
        match value {
            Either::Step(mut call) => print!("either {} ", call()),
            Either::Nothing => println!("either nothing"),
        }
    }
}

fn cells() {
    let slice: Rc<[i32]> = Rc::new([1, 2, 3]);
    let other = Rc::clone(&slice);
    let sized = Rc::new(RefCell::new([6, 7]));
    let sliced: Rc<RefCell<[i32]>> = sized.clone();
    sliced.borrow_mut()[0] = 60;
    sized.borrow_mut()[1] = 70;
    let weak_sized = Rc::downgrade(&sized);
    let weak: Weak<RefCell<[i32]>> = weak_sized;
    println!(
        "{slice:?} {} {} {:?} {:?} {:?}",
        other.len(),
        Rc::strong_count(&slice),
        sized.borrow(),
        sliced.borrow(),
        weak.upgrade().map(|cell| cell.borrow()[1])
    );
    let mut held = RefCell::new([8, 9]);
    let lent: &mut RefCell<[i32]> = &mut held;
    lent.borrow_mut()[1] = 90;
    let boxed: Box<RefCell<[i32]>> = Box::new(RefCell::new([10, 11]));
    boxed.borrow_mut()[0] = 100;
    let plain = Cell::new([12, 13]);
    let viewed: &Cell<[i32]> = &plain;
    let _ = viewed;
    println!(
        "{:?} {:?} {:?}",
        held.borrow(),
        boxed.borrow(),
        plain.into_inner()
    );
    let count = Cell::new(0);
    let callback: Rc<RefCell<dyn FnMut() -> i32 + '_>> = Rc::new(RefCell::new(|| {
        count.set(count.get() + 1);
        count.get()
    }));
    let again = Rc::clone(&callback);
    let first = (callback.borrow_mut())();
    let second = (again.borrow_mut())();
    println!("callback {first} {second} {}", Rc::strong_count(&callback));
    let called = Rc::new(|value: i32| value + 1);
    let concrete = Rc::downgrade(&called);
    let function: Weak<dyn Fn(i32) -> i32> = concrete;
    println!("weak function {:?}", function.upgrade().map(|call| call(6)));
    drop(called);
    println!("weak function dropped {}", function.upgrade().is_none());
}

/// Ready once polled as many more times as it holds.
struct Countdown(u32);

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<&'static str> {
        if self.0 == 0 {
            return Poll::Ready("lift off");
        }
        self.0 -= 1;
        *context = Context::from_waker(Waker::noop());
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

fn polled(mut future: Pin<Box<dyn Future<Output = &'static str>>>) {
    let mut context = Context::from_waker(Waker::noop());
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(said) = future.as_mut().poll(&mut context) {
            println!("{said} after {polls} polls");
            break;
        }
    }
}

fn futures() {
    polled(Box::pin(Countdown(2)));
    let counted: Rc<dyn Future<Output = &'static str>> = Rc::new(Countdown(1));
    let other = Rc::clone(&counted);
    println!("crate future counts {}", Rc::strong_count(&other));
    let concrete = Rc::new(Countdown(0));
    let weak_concrete = Rc::downgrade(&concrete);
    let weak: Weak<dyn Future<Output = &'static str>> = weak_concrete;
    println!("weak future {}", weak.upgrade().is_some());
    let cell: Rc<RefCell<dyn Future<Output = &'static str> + Unpin>> =
        Rc::new(RefCell::new(Countdown(0)));
    let mut context = Context::from_waker(Waker::noop());
    let polled_cell = Pin::new(&mut *cell.borrow_mut()).poll(&mut context);
    println!("cell future {polled_cell:?}");
    let block: Rc<RefCell<dyn Future<Output = u8>>> = Rc::new(RefCell::new(async { 4 }));
    println!("block cell counts {}", Rc::strong_count(&block));

    let loud = Loud("block");
    let block: Rc<dyn Future<Output = &'static str>> = Rc::new(async move {
        let held = loud;
        held.0
    });
    let shared = Rc::clone(&block);
    println!("block counts {}", Rc::strong_count(&block));
    drop(block);
    println!("block dropped once");
    drop(shared);
    println!("futures end");
}

/// Folds `start` through each closure a `Cow` borrows or owns, as generic code that takes each
/// as a function.
fn cow_steps<F: Fn(i32) -> i32 + Clone>(steps: Cow<'_, [F]>, start: i32) -> i32 {
    let owned = matches!(steps, Cow::Owned(_));
    let folded = steps.iter().fold(start, |value, step| step(value));
    if owned {
        folded.saturating_neg()
    } else {
        folded
    }
}

fn cows() {
    let doubled = |value: i32| value.saturating_mul(2);
    let borrowed = [doubled, doubled];
    println!(
        "borrowed cow {}",
        cow_steps(Cow::Borrowed(&borrowed[..]), 3)
    );
    let owned = vec![doubled, doubled, doubled];
    println!("owned cow {}", cow_steps(Cow::Owned(owned), 3));
}

pub fn main() {
    crossings();
    copies();
    cells();
    named();
    futures();
    cows();
}
