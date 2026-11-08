//! Covers: fixtures::generic_drops.
//! A value whose type is a type parameter is dropped by the generic code that owns it, with the
//! drop of the type it was instantiated with: kept, discarded, overwritten, held by a generic
//! struct, a closure, a trait default, a generic method, a function pointer, an associated type,
//! an iterator's items, an operator's output and a future's output.

use std::future::Future;
use std::ops::Add;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use crate::kit::Loud;

fn consume<T>(_value: T) {
    println!("in consume");
}

fn keep_first<T>(first: T, _second: T) -> T {
    first
}

fn keep_if<T>(value: T, keep: bool) -> Option<T> {
    if keep { Some(value) } else { None }
}

fn forward<T>(value: T) {
    println!("forwarding");
    consume(value);
    println!("forwarded");
}

fn clear<T>(values: &mut Vec<T>) -> usize {
    let count = values.len();
    values.clear();
    count
}

fn overwrite<T>(mut slot: T, value: T) -> T {
    let _seen = &slot;
    slot = value;
    println!("overwritten");
    slot
}

fn replace_with<T>(slot: &mut T, value: T) {
    *slot = value;
    println!("replaced");
}

fn first_of<T>(pair: &mut (T, T)) -> &mut T {
    &mut pair.0
}

fn pair_first<A, B>(pair: (A, B)) -> A {
    pair.0
}

struct Holder<T> {
    value: T,
}

impl<T> Holder<T> {
    fn into_value(self) -> T {
        self.value
    }

    fn discard(self) {
        println!("discarding a holder");
    }

    fn replace(&mut self, value: T) -> T {
        std::mem::replace(&mut self.value, value)
    }
}

/// A generic struct with its own `Drop`: it runs before its parameter's field drops.
struct Guard<T> {
    label: &'static str,
    held: T,
}

impl<T> Drop for Guard<T> {
    fn drop(&mut self) {
        println!("guard {} lets go", self.label);
    }
}

fn guarded<T>(held: T) {
    let _holder = Holder {
        value: Guard {
            label: "generic",
            held,
        },
    };
    println!("guarded");
}

trait Finish {
    fn finish(self);

    fn abandon(self)
    where
        Self: Sized,
    {
        println!("abandoned");
    }
}

impl<T> Finish for Holder<T> {
    fn finish(self) {
        println!("finishing a holder");
    }
}

impl Finish for Loud {
    fn finish(self) {
        println!("finishing {}", self.0);
    }
}

fn finish_then_abandon<F: Finish>(first: F, second: F) {
    first.finish();
    second.abandon();
    println!("after abandon");
}

fn call_later<T>(value: T) -> impl FnOnce() {
    move || {
        let _held = value;
        println!("called");
    }
}

trait Sink {
    fn accept<U>(&self, value: U);

    fn describe<U: std::fmt::Debug>(&self, value: U) -> String;

    fn accept_twice<U>(&self, first: U, second: U) {
        println!("accepting two");
        self.accept(first);
        self.accept(second);
    }
}

struct Quiet;

impl Sink for Quiet {
    fn accept<U>(&self, _value: U) {
        println!("accepted");
    }

    fn describe<U: std::fmt::Debug>(&self, value: U) -> String {
        format!("described {value:?}")
    }
}

fn feed<S: Sink>(sink: &S) {
    sink.accept(Loud("sink one"));
    println!("{} {}", sink.describe(7), sink.describe("text"));
    sink.accept_twice(Loud("sink two"), Loud("sink three"));
}

fn apply<T>(value: T, function: fn(T)) {
    function(value);
}

fn apply_once<T, F: FnOnce(T)>(value: T, function: F) {
    function(value);
}

fn apply_to<S, T>(sink: &S, value: T, function: fn(&S, T)) {
    function(sink, value);
}

trait Maker {
    type Made;

    fn make(&self) -> Self::Made;
}

struct LoudMaker(&'static str);

impl Maker for LoudMaker {
    type Made = Loud;

    fn make(&self) -> Loud {
        Loud(self.0)
    }
}

struct NumberMaker;

impl Maker for NumberMaker {
    type Made = i32;

    fn make(&self) -> i32 {
        7
    }
}

fn make_pair<M: Maker>(maker: &M) -> M::Made {
    let first = maker.make();
    let _second = (maker.make(), 1);
    println!("made a pair");
    first
}

trait Factory {
    type Line: Maker;

    fn line(&self) -> Self::Line;
}

struct LoudFactory;

impl Factory for LoudFactory {
    type Line = LoudMaker;

    fn line(&self) -> LoudMaker {
        LoudMaker("lined")
    }
}

fn through_factory<F: Factory>(factory: &F) {
    let _made = factory.line().make();
    println!("through the factory");
}

fn drain<I: Iterator>(items: I) -> usize {
    let mut count = 0;
    for _item in items {
        count += 1;
        println!("item {count}");
    }
    count
}

fn first_item<I: Iterator>(mut items: I) -> Option<I::Item> {
    let first = items.next();
    let _second = items.next();
    println!("took two");
    first
}

/// An iterator whose items have drop glue.
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = Loud;

    fn next(&mut self) -> Option<Loud> {
        self.0 = self.0.checked_sub(1)?;
        Some(Loud(if self.0 == 0 { "last" } else { "counted" }))
    }
}

struct Tag(&'static str);

impl Add for Tag {
    type Output = Loud;

    fn add(self, other: Tag) -> Loud {
        println!("adding {} and {}", self.0, other.0);
        Loud("sum")
    }
}

fn add_and_drop<T: Add>(left: T, right: T) {
    let _sum = left + right;
    println!("added");
}

fn run_and_drop<F: Future>(future: F) {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    let _output = loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            break value;
        }
    };
    println!("ran");
}

fn count_owners<T>(shared: Rc<T>) -> usize {
    Rc::strong_count(&shared)
}

#[expect(
    drop_bounds,
    reason = "an explicit `Drop` bound lowers its own drop glue"
)]
fn explicitly_drop<T: Drop>(value: T, panic_first: bool) {
    println!("explicit Drop bound");
    if panic_first {
        panic!("explicit Drop bound panic");
    }
    drop(value);
}

pub fn main() {
    consume(Loud("consumed"));
    println!("kept {}", keep_first(Loud("first"), Loud("second")).0);
    println!(
        "kept {} {}",
        keep_if(Loud("some"), true).is_some(),
        keep_if(Loud("none"), false).is_none()
    );
    forward(Loud("forwarded"));
    println!(
        "cleared {}",
        clear(&mut vec![Loud("clear one"), Loud("clear two")])
    );
    println!(
        "slot holds {}",
        overwrite(Loud("slot old"), Loud("slot new")).0
    );
    let mut replaced = Loud("replace old");
    replace_with(&mut replaced, Loud("replace new"));
    let mut number = 1;
    replace_with(&mut number, 2);
    let mut pair = (Loud("pair first"), Loud("pair second"));
    first_of(&mut pair).0 = "pair renamed";
    println!("{} {number} {} {}", replaced.0, pair.0.0, pair.1.0);
    println!(
        "pair first {}",
        pair_first((Loud("tuple one"), Loud("tuple two"))).0
    );
    consume(41);
    consume(String::from("text"));
    println!(
        "out of the holder {}",
        Holder {
            value: Loud("held")
        }
        .into_value()
        .0
    );
    Holder {
        value: Loud("discarded"),
    }
    .discard();
    let mut holder = Holder {
        value: Loud("holder old"),
    };
    drop(holder.replace(Loud("holder new")));
    println!("holder keeps {}", holder.value.0);
    guarded(Loud("guarded"));
    let guard = Guard {
        label: "concrete",
        held: Loud("concrete held"),
    };
    println!("guard holds {}", guard.held.0);
    drop(guard);
    finish_then_abandon(
        Holder {
            value: Loud("finished"),
        },
        Holder {
            value: Loud("abandoned"),
        },
    );
    finish_then_abandon(Loud("finished loud"), Loud("abandoned loud"));
    let later = call_later(Loud("called later"));
    println!("made the closure");
    later();
    drop(call_later(Loud("never called")));
    let shared = Rc::new(Loud("shared"));
    println!(
        "owners {} {}",
        count_owners(Rc::clone(&shared)),
        Rc::strong_count(&shared)
    );
    feed(&Quiet);
    Quiet.accept_twice(1, 2);
    apply(Loud("pointer"), consume);
    apply_once(Loud("once"), consume);
    let named: fn(Loud) = consume;
    named(Loud("named"));
    vec![Loud("each one"), Loud("each two")]
        .into_iter()
        .for_each(consume);
    apply_to(&Quiet, Loud("method pointer"), Sink::accept);
    apply_once(Loud("closure"), |value| Quiet.accept(value));
    apply(5, consume);
    println!(
        "kept {} {}",
        make_pair(&LoudMaker("made")).0,
        make_pair(&NumberMaker)
    );
    through_factory(&LoudFactory);
    println!(
        "drained {}",
        drain(vec![Loud("drained one"), Loud("drained two")].into_iter())
    );
    println!(
        "drained {} {}",
        drain(Countdown(2)),
        drain([1, 2, 3].into_iter())
    );
    let first =
        first_item(vec![Loud("item one"), Loud("item two"), Loud("item three")].into_iter());
    println!("first is some {}", first.is_some());
    drop(first);
    add_and_drop(Tag("left"), Tag("right"));
    add_and_drop(1, 2);
    run_and_drop(async { Loud("output") });
    run_and_drop(async { 5 });
    explicitly_drop(Loud("explicit"), false);
    println!("end of main");
}

pub fn panic_case_explicit_drop_bound() {
    explicitly_drop(Loud("explicit panic"), true);
}
