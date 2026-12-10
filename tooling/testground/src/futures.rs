//! Covers: fixtures::async_borrows, fixtures::async_captures, fixtures::async_steps,
//! fixtures::program_async, fixtures::program_async_entries, fixtures::recursive_futures.
//! Async bodies: an `async fn` entry, which the runner blocks on; a future of the crate's that is
//! pending a set number of times and writes the context it is polled with; `.await` in a
//! sequence, a branch, a loop and a match, with values with destructors held across it and
//! dropped where their scopes end; shared and mutable borrows of locals and fields held across
//! an await, inside a struct and in a loop; a body dropped while suspended, and one that panics
//! after an await; captures moved into async blocks and arguments into async fns, polled or
//! never; `dyn Future`s behind `Pin<Box>`, `Rc`, `Weak` and `RefCell`, run by a round-robin
//! executor; a generic join; and async fns that await themselves and each other through a box,
//! each level holding a value with a destructor across its await, dropped while suspended.

use crate::kit::{Loud, Tick};
use std::cell::RefCell;
use std::future::Future;
use std::pin::{Pin, pin};
use std::rc::{Rc, Weak};
use std::task::{Context, Poll, Waker};

/// Pending `remaining` times before it is ready with how many times it was polled.
struct Later {
    remaining: u8,
    polls: u8,
}

impl Future for Later {
    type Output = u8;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<u8> {
        self.polls += 1;
        if self.remaining == 0 {
            return Poll::Ready(self.polls);
        }
        self.remaining -= 1;
        *context = Context::from_waker(Waker::noop());
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

fn later(remaining: u8) -> Later {
    Later {
        remaining,
        polls: 0,
    }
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

async fn add(left: u32, right: u32) -> u32 {
    let _held = Loud("add");
    left + right
}

async fn sum_to(limit: u32) -> u32 {
    let _outer = Loud("sum");
    let mut total = 0;
    let mut index = 0;
    loop {
        if index == limit {
            break;
        }
        total = add(total, index).await;
        index += 1;
    }
    total
}

async fn chosen(flag: bool) -> &'static str {
    let held = Loud("chosen");
    let name = if flag {
        add(1, 2).await;
        "yes"
    } else {
        "no"
    };
    println!("chose {name} holding {}", held.name());
    name
}

async fn matched(value: Option<u32>) -> u32 {
    match value {
        Some(inner) => add(inner, 10).await,
        None => 0,
    }
}

async fn suspended(name: &'static str) -> u32 {
    let outer = Loud(name);
    let mut value = 17;
    let borrowed = &mut value;
    let inner = Loud("inner");
    println!("before {} {borrowed}", outer.name());
    later(1).await;
    *borrowed += 1;
    println!("after {} {borrowed}", inner.name());
    value
}

struct Record {
    value: u32,
    other: u32,
}

struct Borrowed<'a> {
    value: &'a mut u32,
}

async fn borrows() {
    let mut local = 3;
    let borrowed = &mut local;
    later(1).await;
    *borrowed += 4;
    let mut record = Record { value: 5, other: 9 };
    let field = &mut record.value;
    later(1).await;
    *field *= 2;
    let text = String::from("shared");
    let shared = &text;
    let length_before = shared.len();
    later(1).await;
    println!(
        "{local} {} {} {shared} {length_before} {}",
        record.value,
        record.other,
        text.len()
    );
    let mut held_value = 11;
    let held = Borrowed {
        value: &mut held_value,
    };
    later(1).await;
    *held.value += 6;
    let mut total = 0;
    for amount in 1..=3 {
        let running = &mut total;
        later(1).await;
        *running += amount;
        print!("loop {amount} {running} ");
    }
    println!("{held_value} {total}");
}

fn make(label: &'static str) -> impl Future<Output = usize> {
    let captured = Loud(label);
    async move {
        let local = Loud("local");
        println!("body {} {}", captured.name(), local.name());
        captured.name().len()
    }
}

async fn takes(value: Loud) -> usize {
    println!("in takes {}", value.name());
    value.name().len()
}

fn captures() {
    println!("awaited {}", block_on(make("awaited")));
    let never = make("never");
    println!("made never");
    drop(never);
    let moved_in = Loud("moved in");
    block_on(async move {
        let inner = moved_in;
        println!("inner {}", inner.name());
    });
    println!("total {}", block_on(takes(Loud("argument"))));
    let unpolled = takes(Loud("unpolled"));
    drop(unpolled);
    println!("captures end");
}

type BoxFuture<T> = Pin<Box<dyn Future<Output = T>>>;

async fn countdown(name: &'static str, remaining: u8, value: i32) -> String {
    later(remaining).await;
    format!("{name}={value}")
}

async fn doubled(value: i32) -> i32 {
    later(1).await;
    value * 2
}

async fn pipeline(value: i32) -> String {
    let first = doubled(value).await;
    later(1).await;
    format!("pipeline:{}", doubled(first + 1).await)
}

async fn join<A: Future, B: Future>(left: A, right: B) -> (A::Output, B::Output) {
    let left = left.await;
    (left, right.await)
}

fn run_all<T>(mut futures: Vec<BoxFuture<T>>) -> Vec<T> {
    let mut context = Context::from_waker(Waker::noop());
    let mut completed = Vec::new();
    while !futures.is_empty() {
        let mut index = 0;
        while index < futures.len() {
            match futures[index].as_mut().poll(&mut context) {
                Poll::Ready(value) => {
                    drop(futures.remove(index));
                    completed.push(value);
                }
                Poll::Pending => index += 1,
            }
        }
    }
    completed
}

fn executor() {
    let countdowns: Vec<BoxFuture<String>> = vec![
        Box::pin(countdown("slow", 3, 30)),
        Box::pin(countdown("fast", 0, 10)),
        Box::pin(countdown("middle", 1, 20)),
    ];
    println!("{:?}", run_all(countdowns));
    let programs: Vec<BoxFuture<String>> = vec![
        Box::pin(pipeline(3)),
        Box::pin(async {
            later(1).await;
            "block:done".to_owned()
        }),
        Box::pin(async move {
            let captured = String::from("moved");
            later(1).await;
            format!("block:{captured}")
        }),
    ];
    println!("{:?}", run_all(programs));
    let joined: Vec<BoxFuture<(i32, i32)>> = vec![
        Box::pin(join(doubled(4), doubled(7))),
        Box::pin(join(async { 5 }, async { 9 })),
    ];
    println!("{:?}", run_all(joined));
}

fn shared_futures() {
    let counted: Rc<dyn Future<Output = u8>> = Rc::new(later(1));
    let other = Rc::clone(&counted);
    let concrete = Rc::new(later(0));
    let weak_concrete = Rc::downgrade(&concrete);
    let weak: Weak<dyn Future<Output = u8>> = weak_concrete;
    println!("{} {}", Rc::strong_count(&other), weak.upgrade().is_some());
    let cell: Rc<RefCell<dyn Future<Output = u8> + Unpin>> = Rc::new(RefCell::new(later(0)));
    let mut context = Context::from_waker(Waker::noop());
    let polled = Pin::new(&mut *cell.borrow_mut()).poll(&mut context);
    let block: Rc<RefCell<dyn Future<Output = u8>>> = Rc::new(RefCell::new(async { 4 }));
    println!("{polled:?} {}", Rc::strong_count(&block));
    let loud = Loud("block");
    let block: Rc<dyn Future<Output = &'static str>> = Rc::new(async move {
        let held = loud;
        held.name()
    });
    let shared = Rc::clone(&block);
    drop(block);
    println!("block dropped once");
    drop(shared);
}

async fn descend(depth: u8) -> u8 {
    let held = Tick(depth);
    if depth == 0 {
        later(1).await;
        return 0;
    }
    let below = Box::pin(descend(depth - 1)).await;
    below + held.0
}

async fn even(depth: u8) -> bool {
    let _held = Tick(depth + 100);
    if depth == 0 {
        return true;
    }
    Box::pin(odd(depth - 1)).await
}

async fn odd(depth: u8) -> bool {
    if depth == 0 {
        return false;
    }
    Box::pin(even(depth - 1)).await
}

/// Holds nothing with a destructor but the box of itself.
async fn bare(depth: u8) -> u32 {
    if depth == 0 {
        later(1).await;
        return 1;
    }
    Box::pin(bare(depth - 1)).await * 2
}

async fn recursive() {
    println!("descend {}", descend(3).await);
    println!("even {} {}", even(4).await, even(3).await);
    println!("bare {}", bare(5).await);
    let mut context = Context::from_waker(Waker::noop());
    let mut future = Box::pin(descend(2));
    println!(
        "pending {}",
        future.as_mut().poll(&mut context).is_pending()
    );
    drop(future);
    let mut future = Box::pin(bare(3));
    println!(
        "pending {}",
        future.as_mut().poll(&mut context).is_pending()
    );
    drop(future);
}

pub async fn main() {
    let first = Loud("first");
    println!("polled {} times", later(3).await);
    println!(
        "sum {} {} {}",
        sum_to(4).await,
        sum_to(0).await,
        sum_to(2).await
    );
    println!("{} {}", chosen(true).await, chosen(false).await);
    println!("matched {} {}", matched(Some(5)).await, matched(None).await);
    println!("suspended {}", suspended("awaited").await);
    let mut future = Box::pin(suspended("dropped"));
    let mut context = Context::from_waker(Waker::noop());
    println!(
        "pending {}",
        future.as_mut().poll(&mut context).is_pending()
    );
    drop(future);
    let block = async {
        let inner = Loud("async block");
        later(2).await;
        inner.name().len()
    };
    println!("block {}", block.await);
    borrows().await;
    recursive().await;
    drop(first);
    captures();
    executor();
    shared_futures();
}

pub async fn panic_case_after_an_await() {
    let _held = Loud("held");
    let polls = later(2).await;
    let limit: u8 = "1".parse().unwrap_or(0);
    assert!(polls <= limit, "polled {polls} times");
}

pub fn panic_case_borrow_live_after_suspension() {
    block_on(async {
        let outer = Loud("panic outer");
        let mut value = 23;
        let borrowed = &mut value;
        let inner = Loud("panic inner");
        later(1).await;
        *borrowed += 2;
        println!("panicking {} {} {borrowed}", outer.name(), inner.name());
        panic!("panic with async borrow");
    });
}

pub fn panic_case_async_assertion() {
    let results = run_all(vec![Box::pin(countdown("only", 1, 1))]);
    assert_eq!(results, ["wrong=1"], "async result mismatch");
}
