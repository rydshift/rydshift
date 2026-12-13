//! Mutable references generic code makes, reached by a bound or a trait object of a standard
//! trait or of one of the crate's whose associated type is fixed, through a cell, in a box and
//! by a slice's own iterator in a field.

use std::borrow::{Borrow, BorrowMut};
use std::cell::RefCell;
use std::ops::{Deref, DerefMut, Index, IndexMut};

#[derive(Debug, Clone, PartialEq)]
struct Counter {
    count: i32,
}

struct Guard<Value> {
    value: Value,
    list: Vec<Value>,
}

impl<Value> AsMut<Value> for Guard<Value> {
    fn as_mut(&mut self) -> &mut Value {
        &mut self.value
    }
}
impl<Value> Borrow<Vec<Value>> for Guard<Value> {
    fn borrow(&self) -> &Vec<Value> {
        &self.list
    }
}
impl<Value> BorrowMut<Vec<Value>> for Guard<Value> {
    fn borrow_mut(&mut self) -> &mut Vec<Value> {
        &mut self.list
    }
}
impl<Value> Deref for Guard<Value> {
    type Target = Value;
    fn deref(&self) -> &Value {
        &self.value
    }
}
impl<Value> DerefMut for Guard<Value> {
    fn deref_mut(&mut self) -> &mut Value {
        &mut self.value
    }
}
impl<Value> Index<usize> for Guard<Value> {
    type Output = Value;
    fn index(&self, at: usize) -> &Value {
        &self.list[at]
    }
}
impl<Value> IndexMut<usize> for Guard<Value> {
    fn index_mut(&mut self, at: usize) -> &mut Value {
        &mut self.list[at]
    }
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn share<'a, Value>(cell: &RefCell<Vec<&'a mut Value>>, list: &'a mut Vec<Value>) {
    for value in list.iter_mut() {
        cell.borrow_mut().push(value);
    }
}

#[expect(clippy::redundant_allocation, reason = "a borrow held in a box")]
fn boxed<Value>(value: &mut Value) -> Box<&mut Value> {
    Box::new(value)
}

struct Walk<'a> {
    rest: std::slice::IterMut<'a, Counter>,
    numbers: std::slice::IterMut<'a, i32>,
}

fn bump(counter: &mut Counter) {
    counter.count += 1;
}

fn guard() -> Guard<Counter> {
    Guard {
        value: Counter { count: 1 },
        list: vec![Counter { count: 2 }, Counter { count: 3 }],
    }
}

#[expect(
    clippy::explicit_auto_deref,
    reason = "a place reached through two borrows"
)]
fn reached<Held>(held: &mut Held) -> i32
where
    Held: AsMut<Counter>
        + DerefMut<Target = Counter>
        + IndexMut<usize, Output = Counter>
        + BorrowMut<Vec<Counter>>,
{
    held.as_mut().count += 1;
    bump(held.as_mut());
    held.deref_mut().count += 1;
    (**held).count += 1;
    held[0].count = 5;
    bump(&mut held[0]);
    let list: &mut Vec<Counter> = held.borrow_mut();
    list.push(Counter { count: 1000 });
    list.iter().map(|counter| counter.count).sum()
}

trait Slot {
    type Out;
    fn slot(&mut self) -> &mut Self::Out;
    fn slots(&mut self) -> Vec<&mut Self::Out>;
    fn maybe(&mut self) -> Option<&mut Self::Out> {
        Some(self.slot())
    }
}
impl<Value> Slot for Guard<Value> {
    type Out = Value;
    fn slot(&mut self) -> &mut Value {
        &mut self.value
    }
    fn slots(&mut self) -> Vec<&mut Value> {
        self.list.iter_mut().collect()
    }
}
trait Keep<Value> {
    fn keep(&mut self) -> &mut Value;
    fn pair(&mut self) -> (&mut Value, usize) {
        (self.keep(), 7)
    }
}
impl<Value> Keep<Value> for Guard<Value> {
    fn keep(&mut self) -> &mut Value {
        &mut self.value
    }
}
fn slotted<Held: Slot<Out = Counter> + Keep<Counter>>(held: &mut Held) {
    held.slot().count += 1;
    bump(held.slot());
    for counter in held.slots() {
        counter.count += 2;
    }
    for counter in held.slots() {
        bump(counter);
    }
    if let Some(counter) = held.maybe() {
        counter.count += 1;
    }
    held.maybe().map(bump);
    bump(held.keep());
    held.pair().0.count += 1;
    let (counter, by) = held.pair();
    counter.count += by as i32;
}

trait Reached: AsMut<Counter> + DerefMut<Target = Counter> {
    fn twice(&mut self) -> &mut Counter {
        self.as_mut().count *= 2;
        self.as_mut()
    }
}
impl Reached for Guard<Counter> {}

#[expect(
    clippy::explicit_auto_deref,
    reason = "a place reached through two borrows"
)]
pub fn main() {
    let mut second = guard();
    println!(
        "{} {:?} {:?}",
        reached(&mut second),
        second.value,
        second.list
    );
    {
        let object: &mut dyn Reached = &mut second;
        object.twice().count += 1;
        object.as_mut().count += 1;
        bump(object.deref_mut());
        bump(object.twice());
    }
    println!("{:?}", second.value);
    slotted(&mut second);
    {
        let object: &mut dyn Slot<Out = Counter> = &mut second;
        object.slot().count += 1;
        bump(object.slot());
        for counter in object.slots() {
            bump(counter);
        }
        if let Some(counter) = object.maybe() {
            bump(counter);
        }
        let keeping: &mut dyn Keep<Counter> = &mut second;
        bump(keeping.keep());
        keeping.pair().0.count -= 1000;
    }
    println!("{:?} {:?}", second.value, second.list);
    let mut first = guard();
    {
        let object: &mut dyn AsMut<Counter> = &mut first;
        object.as_mut().count += 10;
        *object.as_mut() = Counter {
            count: object.as_mut().count * 2,
        };
        bump(object.as_mut());
    }
    println!("{:?}", first.value);
    {
        let object: &mut dyn BorrowMut<Vec<Counter>> = &mut first;
        object.borrow_mut().push(Counter { count: 9 });
        object.borrow_mut()[0].count += 5;
    }
    println!("{:?}", first.list);
    {
        let object: &mut dyn DerefMut<Target = Counter> = &mut first;
        object.deref_mut().count += 100;
        bump(&mut **object);
        **object = Counter {
            count: object.count + 1,
        };
    }
    println!("{:?}", first.value);
    {
        let object: &mut dyn IndexMut<usize, Output = Counter> = &mut first;
        object[1].count += 7;
        bump(&mut object[1]);
        object[2] = Counter { count: 70 };
        let place = object.index_mut(0);
        place.count = -1;
    }
    println!("{:?}", first.list);

    let mut list = vec![Counter { count: 1 }, Counter { count: 2 }];
    let mut other = vec![Counter { count: 5 }];
    {
        let cell = RefCell::new(Vec::new());
        share(&cell, &mut list);
        share(&cell, &mut other);
        for counter in cell.borrow_mut().iter_mut() {
            counter.count *= 3;
        }
        bump(cell.borrow_mut()[2]);
        println!("{}", cell.borrow().len());
    }
    println!("{list:?} {other:?}");

    let mut number = 4;
    {
        let mut held = Box::new(&mut number);
        **held += 1;
        let again = boxed(&mut *held);
        ***again += 10;
    }
    let mut counter = Counter { count: 0 };
    {
        let held = boxed(&mut counter);
        held.count += 6;
        bump(*held);
    }
    println!("{number} {counter:?}");

    let mut numbers = [1, 2, 3];
    {
        let mut walk = Walk {
            rest: list.iter_mut(),
            numbers: numbers.iter_mut(),
        };
        println!("{:?} {:?}", walk.rest, walk.numbers);
        if let Some(counter) = walk.rest.next() {
            counter.count = 40;
        }
        for number in walk.numbers.by_ref().take(2) {
            *number *= 5;
        }
        println!("{:?} {:?}", walk.rest.as_ref(), walk.numbers);
    }
    println!("{list:?} {numbers:?}");
}
