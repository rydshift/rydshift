//! Covers: fixtures::indexed_track_caller, fixtures::std_forwarded_locations,
//! fixtures::track_caller_closures, fixtures::track_caller_map, fixtures::track_caller_values,
//! fixtures::tracked_library_calls.
//! What `Location::caller` reports: through tracked functions and closures held as values,
//! behind bounds, `dyn` and `impl` of the `Fn` family, function pointers, fields and enums; a
//! tracked method on an indexed place; and the library location a standard forwarding call hands
//! a tracked impl or a tracked closure, through clones of iterators and their adapters' closures.

use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::panic::Location;

#[track_caller]
fn tracked(value: u8) -> u8 {
    println!("tracked {value} at {}", Location::caller());
    value
}

fn through_fn<F: Fn(u8) -> u8>(function: F) -> u8 {
    function(1)
}

fn through_fn_mut<F: FnMut(u8) -> u8>(mut function: F) -> u8 {
    function(2)
}

fn through_fn_once<F: FnOnce(u8) -> u8>(function: F) -> u8 {
    function(3)
}

fn answered() -> impl Fn(u8) -> u8 {
    tracked
}

fn returned(early: bool) -> impl FnMut(u8) -> u8 {
    if early {
        return tracked;
    }
    tracked
}

fn answered_closure() -> impl Fn(u8) -> u8 {
    #[track_caller]
    |value: u8| {
        println!("closure {value} at {}", Location::caller());
        value
    }
}

trait Tally {
    fn tally(&self, value: u8) -> u8;
}

struct Counter;

impl Tally for Counter {
    #[track_caller]
    fn tally(&self, value: u8) -> u8 {
        println!("tally {value} at {}", Location::caller());
        value
    }
}

fn tallied<F: Fn(&Counter, u8) -> u8>(function: F) -> u8 {
    function(&Counter, 9)
}

struct Holder<F> {
    held: F,
}

enum Held<F> {
    Function(F),
}

fn values() {
    let held = tracked;
    held(0);
    through_fn(held);
    through_fn_mut(held);
    through_fn_once(held);
    let boxed: Box<dyn Fn(u8) -> u8> = Box::new(held);
    boxed(4);
    let once: Box<dyn FnOnce(u8) -> u8> = Box::new(tracked);
    once(5);
    let borrowed: &dyn Fn(u8) -> u8 = &held;
    borrowed(6);
    let mut again = tracked;
    let changed: &mut dyn FnMut(u8) -> u8 = &mut again;
    changed(7);
    answered()(8);
    returned(true)(10);
    returned(false)(11);
    let pointer: fn(u8) -> u8 = held;
    pointer(12);
    tallied(<Counter as Tally>::tally);
    let method = <Counter as Tally>::tally;
    method(&Counter, 13);
    (Holder { held: tracked }.held)(14);
    let closure = #[track_caller]
    |value: u8| {
        println!("closure {value} at {}", Location::caller());
        value
    };
    through_fn(closure);
    through_fn_mut(closure);
    let boxed: Box<dyn Fn(u8) -> u8> = Box::new(closure);
    boxed(15);
    answered_closure()(16);
    let holder = Holder { held: closure };
    (holder.held)(17);
    let Held::Function(function) = Held::Function(closure);
    function(18);
    let cells = [RefCell::new(1), RefCell::new(2)];
    *cells[1].borrow_mut() += 3;
    println!("{} {}", cells[1].borrow(), Location::caller());
}

struct Tracked(&'static str);

impl Clone for Tracked {
    #[track_caller]
    fn clone(&self) -> Self {
        println!("{} clone at {}", self.0, Location::caller());
        Self(self.0)
    }
}

impl PartialEq for Tracked {
    #[track_caller]
    fn eq(&self, other: &Self) -> bool {
        println!("{} eq at {}", self.0, Location::caller());
        self.0 == other.0
    }
}

impl Eq for Tracked {}

#[expect(
    clippy::non_canonical_partial_ord_impl,
    reason = "prints where the standard library calls its own `partial_cmp`"
)]
impl PartialOrd for Tracked {
    #[track_caller]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        println!("{} partial_cmp at {}", self.0, Location::caller());
        Some(self.cmp(other))
    }
}

impl Ord for Tracked {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(other.0)
    }
}

struct Values;

impl Clone for Values {
    #[track_caller]
    fn clone(&self) -> Self {
        println!("iterator clone at {}", Location::caller());
        Self
    }
}

impl Iterator for Values {
    type Item = Tracked;

    fn next(&mut self) -> Option<Tracked> {
        None
    }
}

/// A closure owning a `Tracked` named `$name`, whose clone reports where the library clones it.
macro_rules! tracking {
    ($name:expr, || $body:expr) => {{
        let capture = Tracked($name);
        move || {
            let _held = &capture;
            $body
        }
    }};
    ($name:expr, |$($parameter:tt),*| $body:expr) => {{
        let capture = Tracked($name);
        move |$($parameter),*| {
            let _held = &capture;
            $body
        }
    }};
}

fn forwarded() {
    let _boxed = Box::new(Tracked("box")).clone();
    let _ok =
        Result::<Tracked, Tracked>::Ok(Tracked("result ok")).partial_cmp(&Ok(Tracked("result ok")));
    let _error = Result::<Tracked, Tracked>::Err(Tracked("result err"))
        .partial_cmp(&Err(Tracked("result err")));
    let _vector = vec![Tracked("vec clone")].clone();
    let boxed_slice: Box<[Tracked]> = vec![Tracked("slice clone")].into_boxed_slice();
    let _slice = boxed_slice.clone();
    let _equal = vec![Tracked("slice eq")] == vec![Tracked("slice eq")];
    let mut set = BTreeSet::new();
    let query = Tracked("btree set");
    let _stored = set.get_or_insert_with(&query, |_| Tracked("btree set"));
    let _vector = vec![Tracked("vec into iter")].into_iter().clone();
    let _array = [Tracked("array into iter")].into_iter().clone();
    let _option = Some(Tracked("option into iter")).into_iter().clone();
    let _result = Result::<Tracked, ()>::Ok(Tracked("result into iter"))
        .into_iter()
        .clone();
    let _mapped = Values.map(tracking!("map", |value| value)).clone();
    let _filtered = Values.filter(tracking!("filter", |_| true)).clone();
    let _filtered_map = Values
        .filter_map(tracking!("filter map", |value| Some(value)))
        .clone();
    let _taken = Values.take_while(tracking!("take while", |_| true)).clone();
    let _skipped = Values.skip_while(tracking!("skip while", |_| true)).clone();
    let _mapped_while = Values
        .map_while(tracking!("map while", |value| Some(value)))
        .clone();
    let _scanned = Values
        .scan(
            Tracked("scan state"),
            tracking!("scan", |_, value| Some(value)),
        )
        .clone();
    let _inspected = Values.inspect(tracking!("inspect", |_| ())).clone();
    let _successors = std::iter::successors(
        Some(Tracked("successors value")),
        tracking!("successors", |_| None),
    )
    .clone();
    let _from_fn = std::iter::from_fn(tracking!("from fn", || None::<Tracked>)).clone();
}

struct Named(u8);

impl From<u8> for Named {
    #[track_caller]
    fn from(value: u8) -> Named {
        println!("from {value} at {}", Location::caller());
        Named(value)
    }
}

#[expect(
    clippy::unnecessary_map_on_constructor,
    reason = "`map` is what calls the callable"
)]
#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "`unwrap_or_else` is what calls the closure"
)]
fn library_calls() {
    let closure = #[track_caller]
    |value: u8| {
        println!("library {value} at {}", Location::caller());
        value
    };
    println!("{:?} {:?}", Some(1).map(closure), Some(2).map(tracked));
    let named: Option<Named> = Some(3).map(Into::into);
    println!("{:?}", named.map(|named| named.0));
    let sum = [4_u8, 5].into_iter().fold(
        0,
        #[track_caller]
        |sum, value| {
            println!("fold at {}", Location::caller());
            sum + value
        },
    );
    let mut kept = vec![6_u8, 7];
    kept.retain(
        #[track_caller]
        |value| {
            println!("retain at {}", Location::caller());
            *value > 6
        },
    );
    let other = None.unwrap_or_else(
        #[track_caller]
        || {
            println!("else at {}", Location::caller());
            8
        },
    );
    println!("{sum} {kept:?} {other}");
}

pub fn main() {
    values();
    forwarded();
    library_calls();
}

pub fn panic_case_indexed_borrow_mut() {
    let cells = [RefCell::new(1), RefCell::new(2)];
    let _first = cells[1].borrow_mut();
    let _second = cells[1].borrow_mut();
}

pub fn panic_case_track_caller_map() {
    let tracked = #[track_caller]
    |value: u8| {
        if value == 1 {
            panic!("tracked map");
        }
        value
    };
    let _value = [1].into_iter().map(tracked).next();
}
