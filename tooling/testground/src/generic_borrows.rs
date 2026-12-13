//! Covers: fixtures::made_references, fixtures::made_reference_bounds,
//! fixtures::made_reference_containers, fixtures::made_reference_traits,
//! fixtures::reference_slots.
//! Mutable references generic code makes to what its type parameter stands for, reached by code
//! that names the type: in fields and patterns, iterators, trait objects and collections, through
//! standard traits, futures and functions held as values; and a mutable reference to a mutable
//! reference, which holds the reference written through it.

use std::borrow::{Borrow, BorrowMut};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::future::Future;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

#[derive(Debug, Clone, PartialEq)]
struct Counter {
    count: i32,
}

struct Named<'a, Value> {
    place: &'a mut Value,
    also: Option<&'a mut Value>,
}

enum Either<'a, Value> {
    Place(&'a mut Value),
    Both(&'a mut Value, &'a mut Value),
}

fn named_of<Value>(pair: &mut (Value, Value)) -> Named<'_, Value> {
    let (first, second) = pair;
    Named {
        place: first,
        also: Some(second),
    }
}

fn either_of<Value>(pair: &mut (Value, Value), both: bool) -> Either<'_, Value> {
    let (first, second) = pair;
    if both {
        Either::Both(first, second)
    } else {
        Either::Place(second)
    }
}

fn fields() {
    let mut counters = (Counter { count: 1 }, Counter { count: 2 });
    {
        let named = named_of(&mut counters);
        named.place.count -= 7;
        if let Some(also) = named.also {
            also.count = -also.count;
        }
    }
    if let Either::Place(place) = either_of(&mut counters, false) {
        place.count += 1;
    }
    if let Either::Both(left, right) = either_of(&mut counters, true) {
        std::mem::swap(left, right);
        left.count += 1000;
        *right = Counter { count: 0 };
    }
    let mut numbers = (1, 2);
    {
        let named = named_of(&mut numbers);
        *named.place -= 7;
        if let Some(also) = named.also {
            *also = -*also;
        }
    }
    if let Either::Both(left, right) = either_of(&mut numbers, true) {
        std::mem::swap(left, right);
    }
    let mut vectors = (vec![1_u8], vec![2_u8, 3]);
    if let Some(also) = named_of(&mut vectors).also {
        also.push(1);
        also[0] = 77;
    }
    println!("{counters:?} {numbers:?} {vectors:?}");
}

struct Walk<'a, Value> {
    rest: std::slice::IterMut<'a, Value>,
}

impl<'a, Value> Iterator for Walk<'a, Value> {
    type Item = &'a mut Value;

    fn next(&mut self) -> Option<&'a mut Value> {
        self.rest.next()
    }
}

fn boxed<Value>(list: &mut [Value]) -> Box<dyn Iterator<Item = &mut Value> + '_> {
    Box::new(list.iter_mut())
}

fn opaque<Value>(list: &mut [Value]) -> impl Iterator<Item = &mut Value> {
    list.iter_mut().rev()
}

fn keyed<Value>(list: &mut [Value]) -> BTreeMap<usize, &mut Value> {
    list.iter_mut().enumerate().collect()
}

fn tried<Value>(list: &mut [Value]) -> Result<&mut Value, String> {
    list.first_mut().ok_or_else(|| "none".to_string())
}

fn each<Value>(list: &mut [Value], mut change: impl FnMut((usize, &mut Value))) {
    for pair in list.iter_mut().enumerate() {
        change(pair);
    }
}

fn lent<Value>(list: &mut [Value], change: impl Fn(&mut Vec<&mut Value>)) {
    let mut held: Vec<&mut Value> = list.iter_mut().collect();
    change(&mut held);
}

fn containers() {
    let mut list = vec![Counter { count: 1 }, Counter { count: 2 }];
    for item in boxed(&mut list) {
        item.count += 10;
        *item = Counter {
            count: item.count * 2,
        };
    }
    for item in opaque(&mut list) {
        item.count += 1;
    }
    for item in (Walk {
        rest: list.iter_mut(),
    }) {
        item.count += 1000;
    }
    for (index, item) in keyed(&mut list) {
        item.count += if index == 0 { 3 } else { 4 };
    }
    if let Ok(first) = tried(&mut list) {
        first.count += 5;
    }
    each(&mut list, |(index, item)| {
        item.count += if index == 0 { 100 } else { 200 };
    });
    lent(&mut list, |held| {
        held.swap(0, 1);
        held[0].count *= 2;
    });
    let mut numbers = vec![1, 2];
    for number in opaque(&mut numbers) {
        *number += 1;
    }
    each(&mut numbers, |(_, number)| *number *= 2);
    lent(&mut numbers, |held| {
        held.swap(0, 1);
        *held[0] = 9;
    });
    println!("{list:?} {numbers:?}");
}

struct Guard<Value> {
    cells: Vec<Value>,
}

impl<Value> Index<usize> for Guard<Value> {
    type Output = Value;

    fn index(&self, index: usize) -> &Value {
        &self.cells[index]
    }
}

impl<Value> IndexMut<usize> for Guard<Value> {
    fn index_mut(&mut self, index: usize) -> &mut Value {
        &mut self.cells[index]
    }
}

impl<Value> Deref for Guard<Value> {
    type Target = Value;

    fn deref(&self) -> &Value {
        &self.cells[0]
    }
}

impl<Value> DerefMut for Guard<Value> {
    fn deref_mut(&mut self) -> &mut Value {
        &mut self.cells[0]
    }
}

trait Keep<Value> {
    fn keep(&mut self) -> &mut Value;
    fn take(&mut self, pair: (&mut Value, i32));
}

impl<Value> Keep<Value> for Guard<Value> {
    fn keep(&mut self) -> &mut Value {
        &mut self.cells[0]
    }

    fn take(&mut self, pair: (&mut Value, i32)) {
        for _ in 0..pair.1 {
            std::mem::swap(&mut self.cells[0], pair.0);
        }
    }
}

struct Plain(Counter);

impl Keep<Counter> for Plain {
    fn keep(&mut self) -> &mut Counter {
        &mut self.0
    }

    fn take(&mut self, pair: (&mut Counter, i32)) {
        pair.0.count += pair.1;
    }
}

fn hand<Value>(keeper: &mut impl Keep<Value>, spare: &mut Value) {
    keeper.take((spare, 1));
}

fn traits() {
    let mut guard = Guard {
        cells: vec![Counter { count: 1 }, Counter { count: 2 }],
    };
    guard[0].count += 10;
    guard[1] = Counter { count: 5 };
    guard.count += 1;
    *guard = Counter {
        count: guard.count * 2,
    };
    let mut spare = Counter { count: 50 };
    hand(&mut guard, &mut spare);
    hand(&mut Plain(Counter { count: 0 }), &mut spare);
    let mut keepers: Vec<Box<dyn Keep<Counter>>> =
        vec![Box::new(guard), Box::new(Plain(Counter { count: 7 }))];
    for keeper in &mut keepers {
        keeper.keep().count += 1;
        keeper.take((&mut spare, 1));
        println!("{:?} {spare:?}", keeper.keep());
    }
}

async fn first<Value>(values: &mut [Value]) -> &mut Value {
    &mut values[0]
}

fn finished<Output>(future: impl Future<Output = Output>) -> Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

#[expect(clippy::ptr_arg, reason = "a borrow of a vector in generic code")]
fn head<Value>(values: &mut Vec<Value>) -> &mut Value {
    &mut values[0]
}

fn bump(counter: &mut Counter) -> i32 {
    counter.count += 1;
    counter.count
}

fn through<Value>(value: &mut Value, change: fn(&mut Value) -> i32) -> i32 {
    change(value) + change(value)
}

fn futures_and_functions() {
    let mut rows = vec![vec![Counter { count: 1 }], vec![Counter { count: 2 }]];
    finished(async {
        first(&mut rows).await[0].count += 5;
    });
    finished(first(&mut rows[1])).count += 7;
    for counter in rows.iter_mut().map(head::<Counter>) {
        counter.count += 100;
    }
    let of_head: fn(&mut Vec<Counter>) -> &mut Counter = head::<Counter>;
    of_head(&mut rows[0]).count += 1000;
    println!("{} {rows:?}", through(&mut rows[1][0], bump));
}

fn advance<'a>(slot: &mut &'a mut Counter, next: &'a mut Counter) {
    *slot = next;
}

#[expect(
    clippy::iter_next_slice,
    reason = "a borrow of a borrow the iterator lends"
)]
fn slots() {
    let mut first = Counter { count: 1 };
    let mut second = Counter { count: 2 };
    let mut third = Counter { count: 3 };
    {
        let mut held = &mut first;
        advance(&mut held, &mut second);
        held.count += 10;
        let old = std::mem::replace(&mut held, &mut third);
        old.count += 100;
        held.count += 1000;
    }
    println!("{first:?} {second:?} {third:?}");
    let mut list = [Counter { count: 1 }, Counter { count: 2 }];
    {
        let mut references: Vec<&mut Counter> = list.iter_mut().collect();
        if let Some(reference) = references.iter_mut().next() {
            *reference = &mut first;
        }
        references[0].count = 77;
    }
    println!("{list:?} {first:?}");
}

impl<Value> AsMut<Value> for Guard<Value> {
    fn as_mut(&mut self) -> &mut Value {
        &mut self.cells[1]
    }
}

impl<Value> Borrow<Vec<Value>> for Guard<Value> {
    fn borrow(&self) -> &Vec<Value> {
        &self.cells
    }
}

impl<Value> BorrowMut<Vec<Value>> for Guard<Value> {
    fn borrow_mut(&mut self) -> &mut Vec<Value> {
        &mut self.cells
    }
}

trait Slot {
    type Out;

    fn slots(&mut self) -> Vec<&mut Self::Out>;

    fn maybe(&mut self) -> Option<&mut Self::Out> {
        self.slots().pop()
    }
}

impl<Value> Slot for Guard<Value> {
    type Out = Value;

    fn slots(&mut self) -> Vec<&mut Value> {
        self.cells.iter_mut().collect()
    }
}

trait Reached: AsMut<Counter> + DerefMut<Target = Counter> {
    fn twice(&mut self) -> &mut Counter {
        self.as_mut().count *= 2;
        self.as_mut()
    }
}

impl Reached for Guard<Counter> {}

fn bounded<Held>(held: &mut Held)
where
    Held: Slot<Out = Counter> + IndexMut<usize, Output = Counter> + BorrowMut<Vec<Counter>>,
{
    for counter in held.slots() {
        counter.count += 1;
    }
    held.maybe().map(bump);
    held[0].count *= 10;
    BorrowMut::<Vec<Counter>>::borrow_mut(held).push(Counter { count: 9 });
}

fn share<'a, Value>(cell: &RefCell<Vec<&'a mut Value>>, list: &'a mut [Value]) {
    for value in list {
        cell.borrow_mut().push(value);
    }
}

#[expect(clippy::redundant_allocation, reason = "a borrow held in a box")]
fn in_box<Value>(value: &mut Value) -> Box<&mut Value> {
    Box::new(value)
}

struct Counted<'a> {
    rest: std::slice::IterMut<'a, Counter>,
}

fn bounds() {
    let mut guard = Guard {
        cells: vec![Counter { count: 1 }, Counter { count: 2 }],
    };
    bounded(&mut guard);
    {
        let object: &mut dyn Slot<Out = Counter> = &mut guard;
        object.maybe().map(bump);
        let object: &mut dyn Reached = &mut guard;
        object.twice().count += 1;
        bump(object.deref_mut());
        let object: &mut dyn IndexMut<usize, Output = Counter> = &mut guard;
        object[2].count += 7;
        bump(&mut object[2]);
    }
    {
        let cell = RefCell::new(Vec::new());
        share(&cell, &mut guard.cells);
        for counter in cell.borrow_mut().iter_mut() {
            counter.count *= 3;
        }
        bump(cell.borrow_mut()[1]);
    }
    in_box(&mut guard.cells[0]).count += 6;
    let mut number = 4;
    **in_box(&mut number) += 10;
    let mut counted = Counted {
        rest: guard.cells.iter_mut(),
    };
    counted.rest.next().map(bump);
    println!("{:?} {number}", counted.rest);
    println!("{:?}", guard.cells);
}

pub fn main() {
    bounds();
    fields();
    containers();
    traits();
    futures_and_functions();
    slots();
}
