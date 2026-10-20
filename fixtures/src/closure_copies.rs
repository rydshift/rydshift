//! A closure that takes a value owns its own from where it is made: what it does to it is
//! not seen outside, and what is done outside is not seen in it. A part of a value it takes is
//! its own the same way, and the rest stays where it was.

#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

/// Not `Copy`, and with nothing to drop.
#[derive(Debug)]
struct Plain(i32);

struct Holder {
    plain: Plain,
    other: i32,
}

#[derive(Debug)]
struct Named {
    name: String,
    count: u32,
}

fn counters() {
    let mut count = 0;
    let mut first = move || {
        count += 1;
        count
    };
    let mut second = move || {
        count += 10;
        count
    };
    println!("first {} {}", first(), first());
    println!("second {} {}", second(), second());
    println!("outer {count}");
    count += 100;
    println!("first {} outer {count}", first());
}

fn snapshots() {
    let mut value = 1;
    let read = move || value;
    value += 1;
    println!("read {} value {value}", read());
    let mut point = Point { x: 1, y: 2 };
    let whole = move || point;
    point.x = 5;
    println!("whole {:?} point {point:?}", whole());
}

fn parts() {
    let mut point = Point { x: 1, y: 2 };
    let mut shift = move || {
        point.x += 10;
        point.x
    };
    println!("shift {} {}", shift(), shift());
    point.y += 1;
    println!("point {point:?}");
    let mut named = Named {
        name: String::from("left"),
        count: 3,
    };
    let mut bump = move || {
        named.count += 1;
        named.count
    };
    println!("bump {} {}", bump(), bump());
    named.name.push_str(" behind");
    println!("named {named:?}");
}

fn nested() {
    let mut point = Point { x: 0, y: 0 };
    let mut outer = move || {
        let mut inner = || point.x += 1;
        inner();
        inner();
        point.x
    };
    println!("outer {} {}", outer(), outer());
    println!("point {point:?}");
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
    println!("layered {:?} {:?} {counter}", layered(), layered());
    let mut twice = move || {
        let mut again = move || {
            point.y += 1;
            point.y
        };
        let first = again();
        point.y += 10;
        (first, again(), point.y)
    };
    println!("twice {:?} {:?} {point:?}", twice(), twice());
}

fn boxed() {
    let held = Box::new(Holder {
        plain: Plain(1),
        other: 2,
    });
    let take = || {
        let Plain(value) = held.plain;
        value
    };
    println!("boxed {} {}", take(), held.other);
    let mut point = Box::new(Point { x: 1, y: 1 });
    let mut grow = move || {
        point.x += 1;
        point.x
    };
    println!("grow {} {}", grow(), grow());
}

async fn later(value: i32) -> i32 {
    value
}

pub async fn main() {
    counters();
    snapshots();
    parts();
    nested();
    boxed();
    let mut total = 1;
    let future = async move {
        total += later(2).await;
        total
    };
    total += 100;
    println!("async {} total {total}", future.await);
}
