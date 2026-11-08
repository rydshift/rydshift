//! Covers: fixtures::closure_part_drops, fixtures::closure_clones, fixtures::closure_tuple_clones,
//! fixtures::async_parameter_drops.
//! What a closure owns: a part of a value it takes (the owner keeps and drops the rest), clones
//! of its captures when it is cloned, each going on alone from there, and a clone that panics
//! dropping what it already cloned. An `async fn` takes its parameters apart when first polled.

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

use crate::kit::{Cloned, Loud, PANIC_ON};

struct Pair {
    first: Loud,
    second: Loud,
}

fn pair(first: &'static str, second: &'static str) -> Pair {
    Pair {
        first: Loud(first),
        second: Loud(second),
    }
}

fn parts() {
    let handed = pair("handed first", "handed second");
    let first = move || handed.first;
    println!("handed back {}", first().0.len() + handed.second.0.len());
    let kept = pair("kept first", "kept second");
    let keep = move || {
        let first = &kept.first;
        first.0.len()
    };
    println!("kept {} {} still {}", keep(), keep(), kept.second.0);
    let consumed = pair("consumed first", "consumed second");
    let consume = || drop(consumed.first);
    consume();
    println!("after {}", consumed.second.0);
    let early = pair("early first", "early second");
    let holder = move || {
        let second = &early.second;
        second.0.len()
    };
    drop(holder);
    println!("closure gone, first {}", early.first.0);
    let both = pair("left", "right");
    let left = move || {
        let first = &both.first;
        first.0
    };
    let right = move || {
        let second = &both.second;
        second.0
    };
    println!("{} {}", right(), left());
}

fn total(values: &(Cloned, Cloned, Cloned)) -> u32 {
    values.0.0 + values.1.0 + values.2.0
}

fn twice<F: FnMut() -> u32 + Clone>(mut call: F) -> (u32, u32, u32) {
    let first = call();
    let mut copy = call.clone();
    (first, call(), copy())
}

fn duplicate<F: Clone>(call: &F) -> F {
    call.clone()
}

fn clones() {
    let mut count = 0;
    let tag = String::from("n");
    let mut counter = move || {
        count += 1;
        format!("{tag}{count}")
    };
    counter();
    let mut copy = duplicate(&counter);
    println!("{} {} {} outer {count}", counter(), copy(), copy());
    println!(
        "{:?}",
        twice(move || {
            count += 10;
            count
        })
    );
    let label = String::from("label");
    let labelled = move || format!("{label}:{}", label.len());
    println!("{} {}", labelled(), duplicate(&labelled)());
    let owned = Cloned(3);
    let held = move || {
        let owned = &owned;
        owned.0
    };
    let copy = duplicate(&held);
    println!("{} {}", held(), copy());
    drop(held);
    println!("first dropped");
    drop(copy);
    let values = (Cloned(1), Cloned(2), Cloned(4));
    let tupled = move || total(&values);
    let copy = tupled.clone();
    println!("totals {} {}", tupled(), copy());
    let shared = 5;
    let reads = || shared + 1;
    println!("{} {}", reads(), duplicate(&reads)());
}

/// Pending once, then ready: a point where the body suspends and resumes.
struct Yield(bool);

impl Future for Yield {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

async fn awaited((left, _): (Loud, Loud), last: Loud) -> &'static str {
    println!("awaited {} {}", left.0, last.0);
    Yield(false).await;
    println!("resumed {}", left.0);
    left.0
}

async fn structured(Pair { second, .. }: Pair) -> &'static str {
    Yield(false).await;
    second.0
}

pub async fn main() {
    parts();
    clones();
    println!(
        "result {}",
        awaited(
            (Loud("polled left"), Loud("polled right")),
            Loud("polled last")
        )
        .await
    );
    println!(
        "result {}",
        structured(pair("structured first", "structured second")).await
    );
    drop(awaited(
        (Loud("unpolled left"), Loud("unpolled right")),
        Loud("unpolled last"),
    ));
    println!("suspended");
    let mut future = Box::pin(awaited(
        (Loud("suspended left"), Loud("suspended right")),
        Loud("suspended last"),
    ));
    let polled = future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()));
    println!("pending {}", polled.is_pending());
    drop(future);
    println!("end");
}

pub fn panic_case_part_unwinds() {
    let unwound = pair("unwound first", "unwound second");
    let fail = move || {
        let first = &unwound.first;
        if !first.0.is_empty() {
            panic!("closure panics");
        }
    };
    fail();
}

/// A clone that panics drops the captures it already cloned, the last first.
pub fn panic_case_clone_panics() {
    let (first, second, third) = (Cloned(1), Cloned(2), Cloned(3));
    let held = move || {
        let all = (&first, &second, &third);
        all.0.0 + all.1.0 + all.2.0
    };
    unsafe {
        PANIC_ON = 3;
    }
    let _copy = duplicate(&held);
}

/// One tuple capture: its fields cloned before the panic drop, then the original.
pub fn panic_case_tuple_clone_panics() {
    let values = (Cloned(1), Cloned(2), Cloned(3));
    let tupled = move || total(&values);
    unsafe {
        PANIC_ON = 3;
    }
    let _copy = tupled.clone();
}
