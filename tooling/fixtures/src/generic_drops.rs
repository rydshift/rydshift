//! A value whose type is a type parameter is dropped by the generic code that owns it, with the
//! drop of the type it was instantiated with.

use std::future::Future;
use std::ops::Add;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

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

fn consume_all<T>(values: Vec<T>) -> usize {
    let count = values.len();
    println!("counted {count}");
    count
}

fn clear<T>(values: &mut Vec<T>) {
    values.clear();
    println!("cleared");
}

fn look<T>(_value: &T) {
    println!("looking");
}

fn overwrite<T>(mut slot: T, value: T) -> T {
    look(&slot);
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

fn drop_now<T>(value: T) {
    drop(value);
    println!("after drop");
}

fn pair_first<A, B>(pair: (A, B)) -> A {
    pair.0
}

fn copies<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

struct Holder<T> {
    value: T,
}

impl<T> Holder<T> {
    fn new(value: T) -> Self {
        Self { value }
    }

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

fn hold_and_drop<T>(value: T) {
    let _holder = Holder::new(value);
    println!("held");
}

struct Guard<T> {
    label: &'static str,
    held: T,
}

impl<T> Drop for Guard<T> {
    fn drop(&mut self) {
        println!("guard {} lets go", self.label);
    }
}

fn guard_and_drop<T>(held: T) {
    let _guard = Guard {
        label: "generic",
        held,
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

impl Finish for Noisy {
    fn finish(self) {
        println!("finishing {}", self.0);
    }
}

fn finish_it<F: Finish>(value: F) {
    value.finish();
    println!("finished");
}

fn abandon_it<F: Finish>(value: F) {
    value.abandon();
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
    sink.accept(Noisy("y1"));
    println!("{}", sink.describe(7));
    println!("{}", sink.describe("text"));
    sink.accept_twice(Noisy("y2"), Noisy("y3"));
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

struct NoisyMaker(&'static str);

impl Maker for NoisyMaker {
    type Made = Noisy;

    fn make(&self) -> Noisy {
        Noisy(self.0)
    }
}

struct NumberMaker;

impl Maker for NumberMaker {
    type Made = i32;

    fn make(&self) -> i32 {
        7
    }
}

fn make_and_drop<M: Maker>(maker: &M) {
    let _made = maker.make();
    println!("made");
}

fn make_pair<M: Maker>(maker: &M) -> M::Made {
    let first = maker.make();
    let _second = (maker.make(), 1);
    println!("made a pair");
    first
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

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = Noisy;

    fn next(&mut self) -> Option<Noisy> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(Noisy(if self.0 == 0 { "last" } else { "counted" }))
    }
}

struct Tag(&'static str);

impl Add for Tag {
    type Output = Noisy;

    fn add(self, other: Tag) -> Noisy {
        println!("adding {} and {}", self.0, other.0);
        Noisy("sum")
    }
}

fn add_and_drop<T: Add>(left: T, right: T) {
    let _sum = left + right;
    println!("added");
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn run_and_drop<F: Future>(future: F) {
    let _output = block_on(future);
    println!("ran");
}

trait Factory {
    type Line: Maker;

    fn line(&self) -> Self::Line;
}

struct NoisyFactory;

impl Factory for NoisyFactory {
    type Line = NoisyMaker;

    fn line(&self) -> NoisyMaker {
        NoisyMaker("lined")
    }
}

fn through_factory<F: Factory>(factory: &F) {
    let _made = factory.line().make();
    println!("through the factory");
}

fn count_owners<T>(shared: Rc<T>) -> usize {
    Rc::strong_count(&shared)
}

#[expect(
    drop_bounds,
    reason = "the explicit Drop bound exercises its drop-glue lowering"
)]
fn explicitly_drop<T: Drop>(value: T, panic_first: bool) {
    println!("explicit Drop bound");
    if panic_first {
        panic!("explicit Drop bound panic");
    }
    drop(value);
}

pub fn main() {
    consume(Noisy("a"));
    println!("after consume");

    let kept = keep_first(Noisy("b"), Noisy("c"));
    println!("kept {}", kept.0);

    let some = keep_if(Noisy("d"), true);
    println!("kept some: {}", some.is_some());
    let none = keep_if(Noisy("e"), false);
    println!("kept none: {}", none.is_none());

    forward(Noisy("f"));

    consume_all(vec![Noisy("g1"), Noisy("g2")]);
    println!("after consume_all");

    let mut values = vec![Noisy("h1"), Noisy("h2")];
    clear(&mut values);

    let slot = overwrite(Noisy("i-old"), Noisy("i-new"));
    println!("slot holds {}", slot.0);

    let mut replaced = Noisy("i2-old");
    replace_with(&mut replaced, Noisy("i2-new"));
    println!("replaced holds {}", replaced.0);
    let mut number = 1;
    replace_with(&mut number, 2);
    println!("number is {number}");
    let mut pair = (Noisy("i3-first"), Noisy("i3-second"));
    first_of(&mut pair).0 = "i3-renamed";
    println!("pair holds {} and {}", pair.0.0, pair.1.0);

    drop_now(Noisy("j"));

    let first = pair_first((Noisy("k1"), Noisy("k2")));
    println!("first of the pair is {}", first.0);

    let (left, right) = copies(7);
    println!("copies {left} {right}");
    consume(41);
    consume(String::from("text"));

    let holder = Holder::new(Noisy("l"));
    let value = holder.into_value();
    println!("out of the holder: {}", value.0);
    Holder::new(Noisy("m")).discard();
    let mut holder = Holder::new(Noisy("n-old"));
    let old = holder.replace(Noisy("n-new"));
    println!("replaced {}", old.0);
    drop(old);
    println!("holder keeps {}", holder.value.0);

    hold_and_drop(Noisy("o"));
    guard_and_drop(Noisy("p"));
    let guard = Guard {
        label: "concrete",
        held: Noisy("q"),
    };
    println!("guard holds {}", guard.held.0);
    drop(guard);

    finish_it(Holder::new(Noisy("r")));
    finish_it(Noisy("s"));
    abandon_it(Holder::new(Noisy("t")));
    abandon_it(Noisy("u"));

    let later = call_later(Noisy("v"));
    println!("made the closure");
    later();
    let never_called = call_later(Noisy("w"));
    println!("made another");
    drop(never_called);

    let shared = Rc::new(Noisy("x"));
    println!("owners inside: {}", count_owners(Rc::clone(&shared)));
    println!("owners after: {}", Rc::strong_count(&shared));
    consume(Rc::clone(&shared));
    println!("owners at the end: {}", Rc::strong_count(&shared));

    feed(&Quiet);
    Quiet.accept(Noisy("y4"));
    Quiet.accept_twice(1, 2);

    apply(Noisy("z1"), consume);
    apply_once(Noisy("z2"), consume);
    let named: fn(Noisy) = consume;
    named(Noisy("z3"));
    vec![Noisy("z4"), Noisy("z5")].into_iter().for_each(consume);
    apply_to(&Quiet, Noisy("z6"), Sink::accept);
    apply_once(Noisy("z7"), |value| Quiet.accept(value));
    apply(5, consume);

    make_and_drop(&NoisyMaker("made-1"));
    make_and_drop(&NumberMaker);
    let kept = make_pair(&NoisyMaker("made-2"));
    println!("kept {}", kept.0);
    println!("number {}", make_pair(&NumberMaker));
    println!(
        "drained {}",
        drain(vec![Noisy("d1"), Noisy("d2")].into_iter())
    );
    println!("drained {}", drain(Countdown(2)));
    println!("drained {}", drain([1, 2, 3].into_iter()));
    let first = first_item(vec![Noisy("f1"), Noisy("f2"), Noisy("f3")].into_iter());
    println!("first is some: {}", first.is_some());
    drop(first);

    add_and_drop(Tag("left"), Tag("right"));
    add_and_drop(1, 2);
    run_and_drop(async { Noisy("output") });
    run_and_drop(async { 5 });

    through_factory(&NoisyFactory);
    explicitly_drop(Noisy("explicit"), false);

    println!("end of main");
}

pub fn panic_case_explicit_drop_bound() {
    explicitly_drop(Noisy("explicit panic"), true);
}
