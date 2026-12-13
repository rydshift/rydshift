//! Mutable references generic code makes, reached through the standard library's traits, trait
//! objects, futures, functions held as values and collections of references.

use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::ops::{Deref, DerefMut, Index, IndexMut};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

#[derive(Debug, Clone, PartialEq)]
struct Counter {
    count: i32,
}

struct Grid<Value> {
    cells: Vec<Value>,
}

impl<Value> Index<usize> for Grid<Value> {
    type Output = Value;

    fn index(&self, index: usize) -> &Value {
        &self.cells[index]
    }
}

impl<Value> IndexMut<usize> for Grid<Value> {
    fn index_mut(&mut self, index: usize) -> &mut Value {
        &mut self.cells[index]
    }
}

struct Guard<Value> {
    held: Value,
}

impl<Value> Deref for Guard<Value> {
    type Target = Value;

    fn deref(&self) -> &Value {
        &self.held
    }
}

impl<Value> DerefMut for Guard<Value> {
    fn deref_mut(&mut self) -> &mut Value {
        &mut self.held
    }
}

impl<Value> AsMut<Value> for Guard<Value> {
    fn as_mut(&mut self) -> &mut Value {
        &mut self.held
    }
}

trait Keep<Value> {
    fn keep(&mut self) -> &mut Value;
    fn change(&mut self, change: &mut dyn FnMut(&mut Value));
    fn take(&mut self, pair: (&mut Value, i32));
}

impl<Value: Clone> Keep<Value> for Guard<Value> {
    fn keep(&mut self) -> &mut Value {
        &mut self.held
    }

    fn change(&mut self, change: &mut dyn FnMut(&mut Value)) {
        change(&mut self.held);
    }

    fn take(&mut self, pair: (&mut Value, i32)) {
        for _ in 0..pair.1 {
            std::mem::swap(&mut self.held, pair.0);
        }
    }
}

struct Plain {
    held: Counter,
}

impl Keep<Counter> for Plain {
    fn keep(&mut self) -> &mut Counter {
        &mut self.held
    }

    fn change(&mut self, change: &mut dyn FnMut(&mut Counter)) {
        change(&mut self.held);
    }

    fn take(&mut self, pair: (&mut Counter, i32)) {
        pair.0.count += pair.1;
        self.held = pair.0.clone();
    }
}

fn kept<Value, Keeper: Keep<Value>>(keeper: &mut Keeper, spare: &mut Value) {
    keeper.take((spare, 1));
    keeper.take((keeper_spare(spare), 1));
}

fn keeper_spare<Value>(spare: &mut Value) -> &mut Value {
    spare
}

async fn picked<Value>(values: &mut [Value]) -> Option<&mut Value> {
    values.last_mut()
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

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn head<Value>(values: &mut Vec<Value>) -> &mut Value {
    &mut values[0]
}

fn bump(counter: &mut Counter) -> i32 {
    counter.count += 1;
    counter.count
}

fn bump_number(number: &mut i32) -> i32 {
    *number += 1;
    *number
}

fn through<Value>(value: &mut Value, change: fn(&mut Value) -> i32) -> i32 {
    change(value) + change(value)
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn slots<Value>(values: &mut Vec<Value>) -> VecDeque<&mut Value> {
    values.iter_mut().rev().collect()
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn keyed<Value>(values: &mut Vec<Value>) -> BTreeMap<usize, &mut Value> {
    values.iter_mut().enumerate().collect()
}

#[expect(clippy::ptr_arg, reason = "what a borrow of a vector lends")]
fn lent<Value>(values: &mut Vec<Value>, read: impl Fn(&mut Vec<&mut Value>)) -> usize {
    let mut held: Vec<&mut Value> = values.iter_mut().collect();
    read(&mut held);
    held.len()
}

fn standard_traits() {
    let mut grid = Grid {
        cells: vec![Counter { count: 1 }, Counter { count: 2 }],
    };
    grid[0].count += 10;
    grid[1] = Counter { count: 5 };
    let cell = &mut grid[1];
    cell.count *= 2;
    *cell = Counter {
        count: cell.count + 1,
    };
    println!("{:?}", grid.cells);
    let mut numbers = Grid { cells: vec![1, 2] };
    numbers[0] += 10;
    numbers[1] = 5;
    println!("{:?}", numbers.cells);

    let mut guard = Guard {
        held: Counter { count: 3 },
    };
    guard.count += 1;
    *guard = Counter {
        count: guard.count * 2,
    };
    guard.as_mut().count += 100;
    guard.deref_mut().count += 1000;
    println!("{:?}", guard.held);
    let mut number = Guard { held: 3 };
    *number += 1;
    *number.as_mut() *= 5;
    println!("{:?}", number.held);
}

fn objects() {
    let mut keepers: Vec<Box<dyn Keep<Counter>>> = vec![
        Box::new(Guard {
            held: Counter { count: 1 },
        }),
        Box::new(Plain {
            held: Counter { count: 2 },
        }),
    ];
    let mut spare = Counter { count: 50 };
    for keeper in &mut keepers {
        keeper.keep().count += 1;
        keeper.change(&mut |counter| counter.count *= 10);
        keeper.take((&mut spare, 1));
        println!("{:?} {spare:?}", keeper.keep());
    }
    let mut plain = Plain {
        held: Counter { count: 7 },
    };
    kept(&mut plain, &mut spare);
    println!("{:?} {spare:?}", plain.held);
    let mut guard = Guard {
        held: Counter { count: 8 },
    };
    kept(&mut guard, &mut spare);
    println!("{:?} {spare:?}", guard.held);
}

fn futures() {
    let mut counters = vec![Counter { count: 1 }, Counter { count: 2 }];
    let total = finished(async {
        first(&mut counters).await.count += 5;
        if let Some(last) = picked(&mut counters).await {
            last.count += 7;
            *last = Counter {
                count: last.count * 2,
            };
        }
        counters.iter().map(|counter| counter.count).sum::<i32>()
    });
    finished(first(&mut counters)).count += 1;
    println!("{total} {counters:?}");
    let mut numbers = vec![1, 2];
    *finished(first(&mut numbers)) += 5;
    println!("{numbers:?}");
}

fn functions() {
    let mut counters = vec![Counter { count: 1 }, Counter { count: 2 }];
    let of_head: fn(&mut Vec<Counter>) -> &mut Counter = head::<Counter>;
    of_head(&mut counters).count += 10;
    println!("{}", through(&mut counters[1], bump));
    let mut rows = vec![vec![Counter { count: 4 }], vec![Counter { count: 5 }]];
    for counter in rows.iter_mut().map(head::<Counter>) {
        counter.count += 1;
    }
    if let Some(counter) = rows.first_mut().map(head) {
        counter.count += 100;
    }
    println!("{counters:?} {rows:?}");
    let mut number = 1;
    println!("{} {number}", through(&mut number, bump_number));
}

fn collections() {
    let mut counters = vec![Counter { count: 1 }, Counter { count: 2 }];
    let mut queue = slots(&mut counters);
    if let Some(last) = queue.pop_front() {
        last.count += 10;
    }
    for rest in queue {
        rest.count += 20;
    }
    let mut map = keyed(&mut counters);
    if let Some(second) = map.get_mut(&1) {
        second.count += 100;
    }
    for (index, counter) in map {
        counter.count += if index == 0 { 1 } else { 2 };
    }
    let held = lent(&mut counters, |references| {
        references.swap(0, 1);
        for reference in references.iter_mut() {
            reference.count *= 2;
        }
    });
    println!("{held} {counters:?}");
    let mut numbers = vec![1, 2];
    for number in slots(&mut numbers) {
        *number += 1;
    }
    let held = lent(&mut numbers, |references| {
        references.swap(0, 1);
        *references[0] = 9;
    });
    println!("{held} {numbers:?}");
}

pub fn main() {
    standard_traits();
    objects();
    futures();
    functions();
    collections();
}
