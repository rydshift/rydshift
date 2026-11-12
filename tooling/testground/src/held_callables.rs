//! Covers: fixtures::closure_containers, fixtures::formatted_objects, fixtures::adapted_iterators.
//! Closures in containers handed to generic code, trait objects with formatting supertraits,
//! iterators of the crate's in adapters, `dyn Future`, one-ended ranges and pairs of bounds.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::fmt::{self, Debug, Display, Write};
use std::future::Future;
use std::ops::Bound;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn each<F: Fn() -> u8>(functions: Vec<F>) -> (u8, usize) {
    (
        functions.iter().map(|function| function()).sum(),
        functions.capacity(),
    )
}

fn boxed<F: Fn() -> u8>(function: Box<F>) -> u8 {
    function()
}

fn keyed<F: Fn() -> u8>(functions: HashMap<u8, F>) -> u8 {
    functions.values().map(|function| function()).sum()
}

fn queued<F: FnMut() -> u8>(mut functions: VecDeque<F>) -> u8 {
    functions.iter_mut().map(|function| function()).sum()
}

fn handed_back<F: Fn() -> u8>(function: F) -> Vec<F> {
    vec![function]
}

fn closure_containers() {
    let owned = Noisy(1);
    let mut functions = Vec::with_capacity(4);
    functions.push(move || owned.0 + 1);
    println!("{:?}", each(functions));
    println!("{}", boxed(Box::new(|| 2u8)));
    let captured = Noisy(3);
    println!("{}", keyed(HashMap::from([(1u8, move || captured.0)])));
    let mut counter = 0u8;
    println!(
        "{}",
        queued(VecDeque::from([|| {
            counter += 1;
            counter
        }]))
    );
    let back = handed_back(|| 7u8);
    println!(
        "{} end",
        back.first().map(|function| function()).unwrap_or_default()
    );
}

trait Named: Debug + Display {
    fn name(&self) -> String;
    fn shared_name(self: Rc<Self>) -> String;
    fn pinned(self: Pin<&mut Self>) -> usize;
}

#[derive(Debug)]
struct Tag(String);

impl Display for Tag {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "#{}", self.0)
    }
}

impl Named for Tag {
    fn name(&self) -> String {
        self.0.clone()
    }

    fn shared_name(self: Rc<Self>) -> String {
        format!("{}x{}", self.0, Rc::strong_count(&self))
    }

    fn pinned(self: Pin<&mut Self>) -> usize {
        self.0.len()
    }
}

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for dyn Named {
    fn describe(&self) -> String {
        format!("named {self}")
    }
}

fn generic_name<T: Named + ?Sized>(value: &T) -> String {
    format!("{} {value:?} {value}", value.name())
}

fn shown<T: Display + ?Sized>(value: &T) -> String {
    value.to_string()
}

#[expect(
    clippy::unnecessary_box_pin,
    reason = "the fixture holds a trait object pinned in a box"
)]
fn formatted_objects() {
    let shared: Rc<dyn Named> = Rc::new(Tag(String::from("c")));
    let boxed: Box<dyn Named> = Box::new(Tag(String::from("b")));
    let mut pinned = Box::pin(Tag(String::from("ppp")));
    let pinned_dyn: Pin<&mut dyn Named> = pinned.as_mut();
    println!(
        "{} {} {}",
        generic_name(&*shared),
        shown(&*boxed),
        boxed.describe()
    );
    println!(
        "{} {}",
        pinned_dyn.pinned(),
        Rc::clone(&shared).shared_name()
    );
}

struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (usize::from(self.0), Some(usize::from(self.0)))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u8> {
        self.next().map(|value| value + 100)
    }
}

impl ExactSizeIterator for Countdown {}

fn back<I: DoubleEndedIterator>(mut iterator: I) -> Option<I::Item> {
    iterator.next_back()
}

fn length<I: ExactSizeIterator>(iterator: I) -> usize {
    iterator.len()
}

fn polled<F: Future + ?Sized>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

fn boxed_future(value: u8) -> Pin<Box<dyn Future<Output = u8>>> {
    Box::pin(async move { value + 1 })
}

#[expect(
    clippy::useless_vec,
    reason = "the fixture holds iterators and bounds over a vector"
)]
#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "the fixture holds an iterator of the crate's handed on through `&mut`"
)]
fn adapted_iterators() {
    let zipped: Vec<(u8, u8)> = Countdown(2).zip(Countdown(2)).rev().collect();
    let chained: Vec<u8> = Countdown(1).chain(Countdown(2)).rev().collect();
    println!("{zipped:?} {chained:?}");
    let values = vec![1u8, 2, 3];
    let mut countdown = Countdown(3);
    println!(
        "{:?} {:?} {:?} {} {} {}",
        back(&mut values.iter()),
        back(Box::new(Countdown(2))),
        back(&mut countdown),
        length(Box::new(values.iter())),
        length(&mut Countdown(4)),
        countdown.len()
    );

    let mut first = boxed_future(1);
    let mut list: Vec<Pin<Box<dyn Future<Output = u8>>>> =
        vec![boxed_future(2), Box::pin(async { 9 })];
    let polls: Vec<Poll<u8>> = list
        .iter_mut()
        .map(|future| polled(future.as_mut()))
        .collect();
    println!("{:?} {polls:?}", polled(first.as_mut()));

    println!(
        "{} {} {} {} {}",
        (2..).contains(&1),
        (..3).contains(&2),
        (..=3u8).contains(&3),
        (1.5f64..).contains(&f64::NAN),
        ("b"..).contains(&"c")
    );

    let tree = BTreeMap::from([(1u8, 'a'), (2, 'b'), (3, 'c')]);
    let after: Vec<_> = tree
        .range((Bound::Excluded(1u8), Bound::Unbounded))
        .collect();
    let between: Vec<_> = tree
        .range((Bound::Included(&2u8), Bound::Included(&3u8)))
        .collect();
    println!("{after:?} {between:?}");

    let values = vec![1u8, 2, 3, 4];
    let bounds = (Bound::Included(1usize), Bound::Excluded(3));
    let text_bounds = (Bound::Excluded(0usize), Bound::Included(2));
    println!(
        "{:?} {} {:?}",
        &values[bounds],
        &"hello"[text_bounds],
        values.get(bounds)
    );

    let mut unit = ();
    unit.extend([(), ()]);
    let mut written: Box<dyn Write> = Box::new(String::new());
    let outcome = write!(written, "{unit:?}-{}", 7);
    println!("{outcome:?}");
}

pub fn main() {
    closure_containers();
    formatted_objects();
    adapted_iterators();
}
