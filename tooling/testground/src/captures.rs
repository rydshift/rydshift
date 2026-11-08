//! Covers: fixtures::closure_types_test, fixtures::closure_captures, fixtures::closure_copies,
//! fixtures::owning_closures, fixtures::program_closures.
//! What closures capture and own: typed parameters; a `move` closure's own copy of a value, or of
//! a part of one, so neither it nor the owner sees the other's changes, through nested closures,
//! a box and an async block too; captures with destructors dropped with the closure, by a call
//! that consumes it, moved out by its body, and as a panic unwinds out of it; closures boxed,
//! counted, pinned, kept in a map and a vector, cloned, returned as `impl Fn`, `impl FnMut` and
//! `impl FnOnce` and composed generically; a memoizer generic at its closure; recursion through a
//! function pointer and a `&dyn Fn`; listeners writing shared cells.

use crate::kit::{Loud, owning};
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::HashMap;
use std::pin::Pin;
use std::rc::Rc;

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
struct Named {
    name: String,
    count: u32,
}

/// Not `Copy`, and with nothing to drop.
struct Plain(i32);

struct Holder {
    plain: Plain,
    other: i32,
}

fn typed() {
    let add = |left: i32, right: i32| -> i32 { left + right };
    let numbers = [1, 2, 3, 4, 5];
    let doubled: Vec<i32> = numbers.iter().map(|number: &i32| number * 2).collect();
    let evens: Vec<&i32> = numbers
        .iter()
        .filter(|number: &&i32| *number % 2 == 0)
        .collect();
    println!("{} {doubled:?} {evens:?}", add(1, 2));
}

fn copies() {
    let mut count = 0;
    let mut first = move || {
        count += 1;
        count
    };
    let mut second = move || {
        count += 10;
        count
    };
    println!("{} {} {} {} {count}", first(), first(), second(), second());
    count += 100;
    println!("{} {count}", first());
    let mut point = Point { x: 1, y: 2 };
    let whole = move || point;
    let mut shift = move || {
        point.x += 10;
        point.x
    };
    point.x = 5;
    point.y += 1;
    println!("{:?} {} {} {point:?}", whole(), shift(), shift());
    let mut named = Named {
        name: String::from("left"),
        count: 3,
    };
    let mut bump = move || {
        named.count += 1;
        named.count
    };
    println!("{} {}", bump(), bump());
    named.name.push_str(" behind");
    println!("{named:?}");
}

fn nested() {
    let mut point = Point { x: 0, y: 0 };
    let mut outer = move || {
        let mut inner = || point.x += 1;
        inner();
        inner();
        point.x
    };
    println!("{} {} {point:?}", outer(), outer());
    let mut counter = 0;
    let mut layered = move || {
        let mut deeper = move || {
            counter += 1;
            counter
        };
        let seen = deeper();
        counter += 5;
        (seen, deeper(), counter)
    };
    println!("{:?} {:?} {counter}", layered(), layered());
    let mut twice = move || {
        let mut again = move || {
            point.y += 1;
            point.y
        };
        let first = again();
        point.y += 10;
        (first, again(), point.y)
    };
    println!("{:?} {:?} {point:?}", twice(), twice());
    let held = Box::new(Holder {
        plain: Plain(1),
        other: 2,
    });
    let take = || {
        let Plain(value) = held.plain;
        value
    };
    let mut boxed = Box::new(Point { x: 1, y: 1 });
    let mut grow = move || {
        boxed.x += 1;
        boxed.x
    };
    println!("{} {} {} {}", take(), held.other, grow(), grow());
}

fn tuple_name(held: &(Loud, String)) -> (&'static str, usize) {
    (held.0.name(), held.1.len())
}

fn call_twice(callback: &mut dyn FnMut() -> usize) -> usize {
    callback() + callback()
}

fn call_shared(callback: &dyn Fn(i32) -> i32) -> i32 {
    callback(1) + callback(2)
}

fn consume(callback: Box<dyn FnOnce() -> &'static str>) -> &'static str {
    let given = callback();
    println!("consumed");
    given
}

fn doubled(value: i32) -> i32 {
    value * 2
}

fn owning_drops() {
    let counted: Rc<dyn Fn(i32) -> i32> = Rc::new(|value| value + 1);
    let pinned: Pin<Box<dyn Fn(i32) -> i32>> = Box::pin(|value| value + 2);
    println!("{} {}", counted(4), pinned(1));
    {
        let closure = owning!("uncalled", || 1);
        println!("made");
        let _ = &closure;
    }
    {
        let held = Loud("called");
        let mut count = 0;
        let mut closure = move || {
            count += 1;
            held.name().len() + count
        };
        println!("{}", call_twice(&mut closure));
    }
    {
        let closure = owning!("consumed", || 8);
        let consume_once = |callback: Box<dyn FnOnce() -> usize>| callback();
        println!("{}", consume_once(Box::new(closure)));
        println!("after the call");
    }
    let held = Loud("moved");
    let closure = move || {
        let taken = held;
        println!("took {}", taken.name());
        taken.name()
    };
    println!("{}", consume(Box::new(closure)));
    {
        let held = Loud("borrowed");
        let closure = move |value: i32| value * i32::try_from(held.name().len()).unwrap_or(0);
        println!("{} {}", call_shared(&closure), call_shared(&doubled));
    }
    let kept = Loud("kept");
    let moved = Loud("moved too");
    let finish = move || {
        let _borrow = &kept;
        drop(moved);
        println!("finishing");
    };
    let lent = Loud("lent");
    let borrowing = || println!("borrowing {}", lent.name());
    borrowing();
    finish();
    println!("after finish");
    let boxed: Box<dyn FnOnce() -> i32> = {
        let held = Loud("held");
        Box::new(move || {
            let _borrow = &held;
            5
        })
    };
    println!("boxed {}", boxed());
    let mut callbacks: Vec<Box<dyn Fn() -> String>> = Vec::new();
    for label in ["first", "second"] {
        let held = Loud(label);
        callbacks.push(Box::new(move || format!("ran {}", held.name())));
    }
    println!(
        "{:?}",
        callbacks
            .iter()
            .map(|callback| callback())
            .collect::<Vec<_>>()
    );
    drop(callbacks);
    let held = (Loud("tuple"), String::from("value"));
    let closure = move || tuple_name(&held);
    let cloned = closure.clone();
    println!("{:?} {:?}", closure(), cloned());
}

#[derive(Debug)]
struct Event {
    name: String,
    amount: i32,
}

type Listener = Box<dyn FnMut(&Event)>;
type Operation = Box<dyn Fn(f64, f64) -> f64>;
type Comparator = Box<dyn Fn(&str, &str) -> Ordering>;

#[derive(Default)]
struct Bus {
    listeners: Vec<Listener>,
}

impl Bus {
    fn subscribe(&mut self, listener: impl FnMut(&Event) + 'static) {
        self.listeners.push(Box::new(listener));
    }

    fn emit(&mut self, event: &Event) {
        for listener in &mut self.listeners {
            listener(event);
        }
    }
}

fn listeners() {
    let log = Rc::new(RefCell::new(Vec::new()));
    let total = Rc::new(Cell::new(0));
    let mut bus = Bus::default();
    let listener_log = Rc::clone(&log);
    bus.subscribe(move |event| listener_log.borrow_mut().push(event.name.clone()));
    let listener_total = Rc::clone(&total);
    bus.subscribe(move |event| listener_total.set(listener_total.get() + event.amount));
    let tag = Loud("tag");
    bus.subscribe(move |event| println!("{} saw {event:?}", tag.name()));
    println!("count {}", Rc::strong_count(&total));
    bus.emit(&Event {
        name: "open".to_owned(),
        amount: 2,
    });
    bus.emit(&Event {
        name: "close".to_owned(),
        amount: 5,
    });
    drop(bus);
    println!(
        "{:?} {} count {}",
        log.borrow(),
        total.get(),
        Rc::strong_count(&total)
    );
}

fn add_offset(offset: i32) -> impl Fn(i32) -> i32 {
    move |value| value + offset
}

fn counter(start: i32, step: i32) -> impl FnMut() -> i32 {
    let mut value = start;
    move || {
        let result = value;
        value += step;
        result
    }
}

fn boxed_scale(scale: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |value| value * scale)
}

fn compose<A, B, C, F, G>(outer: F, inner: G) -> impl Fn(A) -> C
where
    F: Fn(B) -> C,
    G: Fn(A) -> B,
{
    move |value| outer(inner(value))
}

fn prefixed(prefix: String) -> impl FnOnce(String) -> String {
    move |suffix| prefix + &suffix
}

struct Memoizer<F: Fn(u64) -> u64> {
    calculation: F,
    cache: HashMap<u64, u64>,
}

impl<F: Fn(u64) -> u64> Memoizer<F> {
    fn new(calculation: F) -> Self {
        Self {
            calculation,
            cache: HashMap::new(),
        }
    }

    fn value(&mut self, argument: u64) -> u64 {
        *self
            .cache
            .entry(argument)
            .or_insert_with(|| (self.calculation)(argument))
    }
}

fn factorial(number: u64) -> u64 {
    if number < 2 {
        1
    } else {
        number * factorial(number - 1)
    }
}

fn call_pointer(function: fn(u64) -> u64, number: u64) -> u64 {
    function(number)
}

fn fold_down(number: u64, combine: &dyn Fn(u64, u64) -> u64) -> u64 {
    if number == 0 {
        0
    } else {
        combine(number, fold_down(number - 1, combine))
    }
}

fn returned() {
    let plus_three = add_offset(3);
    let times_four = boxed_scale(4);
    let pipeline = compose(
        |value| format!("value={value}"),
        move |value| times_four(plus_three(value)),
    );
    let mut next = counter(10, 3);
    println!(
        "{} {} {} {} {}",
        pipeline(5),
        add_offset(12)(30),
        next(),
        next(),
        prefixed("hello ".to_owned())("world".to_owned())
    );
    let mut calculator: HashMap<&str, Operation> = HashMap::new();
    calculator.insert("add", Box::new(|left, right| left + right));
    calculator.insert("div", Box::new(|left, right| left / right));
    for name in ["add", "div", "pow"] {
        println!(
            "{name} {:?}",
            calculator.get(name).map(|operation| operation(9.0, 4.0))
        );
    }
    let mut values = [1, 2, 3, 4];
    let mut running = 0;
    for value in &mut values {
        let mut update = || {
            running += *value;
            *value += running;
        };
        update();
    }
    println!("{values:?} {running}");
    let calls = Cell::new(0);
    let mut squares = Memoizer::new(|number| {
        calls.set(calls.get() + 1);
        number * number
    });
    println!(
        "{} {} {} {}",
        squares.value(9),
        squares.value(9),
        squares.value(4),
        calls.get()
    );
    println!(
        "{} {}",
        call_pointer(factorial, 6),
        fold_down(5, &|value, rest| value + rest)
    );
    let mut words = vec!["pear", "fig", "banana", "kiwi", "plum"];
    let comparators: Vec<Comparator> = vec![
        Box::new(|left, right| left.len().cmp(&right.len()).then(left.cmp(right))),
        Box::new(|left, right| right.cmp(left)),
    ];
    for comparator in &comparators {
        words.sort_by(|left, right| comparator(left, right));
        println!("{words:?}");
    }
}

async fn later(value: i32) -> i32 {
    value
}

pub async fn main() {
    typed();
    copies();
    nested();
    owning_drops();
    listeners();
    returned();
    let mut total = 1;
    let future = async move {
        total += later(2).await;
        total
    };
    total += 100;
    println!("async {} total {total}", future.await);
}

pub fn panic_case_closure_body() {
    let held = Loud("unwound");
    let closure = move || -> usize {
        if held.name().len() > 2 {
            panic!("the closure panicked");
        }
        0
    };
    println!("{}", closure());
}

pub fn panic_case_missing_operation() {
    let calculator: HashMap<&str, Operation> = HashMap::new();
    let operation = calculator.get("power").expect("operation must exist");
    println!("{}", operation(2.0, 8.0));
}
