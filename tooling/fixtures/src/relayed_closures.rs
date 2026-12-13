//! A `#[track_caller]` closure handed to generic code, which hands it on to the standard
//! library: it reports the line of the library that calls it, whether it is handed by value or by
//! reference, through a field, a trait, a capture or an opaque type, or through a generic function
//! that also calls it itself.

use std::panic::Location;

#[expect(
    clippy::unnecessary_map_on_constructor,
    reason = "`map` is what calls the callable"
)]
fn mapped<Call: FnOnce(u8) -> u32>(call: Call) -> Option<u32> {
    Some(1).map(call)
}
fn outer<Call: FnOnce(u8) -> u32>(call: Call) -> Option<u32> {
    mapped(call)
}
fn either<Call: Fn(u8) -> u32 + Clone>(call: Call) -> u32 {
    call(1) + Some(2).map(call.clone()).unwrap_or(0) + Some(3).map(&call).unwrap_or(0)
}
#[track_caller]
#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "`unwrap_or_else` is what calls the closure"
)]
fn here<Call: FnOnce() -> u32>(call: Call) -> u32 {
    None.unwrap_or_else(call)
}

struct Runner<Call> {
    call: Call,
}
impl<Call: FnMut(u8) -> u32> Runner<Call> {
    fn run(&mut self) -> Option<u32> {
        Some(4).map(&mut self.call)
    }
}
trait Apply {
    fn apply(self) -> u32;
}
impl<Call: FnOnce() -> u32> Apply for Call {
    #[expect(
        clippy::unnecessary_literal_unwrap,
        reason = "`unwrap_or_else` is what calls the closure"
    )]
    fn apply(self) -> u32 {
        None.unwrap_or_else(self)
    }
}

fn opaque() -> impl Fn(u8) -> u32 {
    #[track_caller]
    |value: u8| {
        println!("opaque {value} {}", Location::caller());
        5
    }
}
fn within<Call: Fn(u8) -> u32>(call: Call) -> u32 {
    let held = move || Some(6).map(&call).unwrap_or(0);
    held() + held()
}
fn lines<Call: FnMut(&u8) -> u32>(values: &[u8], call: Call) -> u32 {
    values.iter().map(call).sum()
}

fn kept<Call: Fn(&&u8) -> bool>(values: &[u8], call: &Call) -> Vec<u8> {
    values.iter().filter(call).copied().collect()
}
fn shown() -> impl Fn(&u8) -> u32 {
    #[track_caller]
    |value: &u8| {
        println!("shown {}", Location::caller());
        *value as u32
    }
}

pub fn main() {
    let tracked = #[track_caller]
    |value: u8| {
        println!("{value} {}", Location::caller());
        value as u32
    };
    println!("{:?}", mapped(tracked));
    println!("{:?}", outer(tracked));
    println!("{}", either(tracked));
    let none = #[track_caller]
    || {
        println!("none {}", Location::caller());
        9
    };
    println!("{}", here(none));
    println!("{}", none.apply());
    let mut total = 0;
    let mut runner = Runner {
        call: #[track_caller]
        |value: u8| {
            total += value as u32;
            println!("{}", Location::caller());
            total
        },
    };
    println!("{:?} {:?}", runner.run(), runner.run());
    println!("{:?}", Some(5).map(opaque()));
    println!("{:?}", mapped(opaque()));
    println!("{}", within(tracked));
    println!("{:?}", mapped(|value| value as u32 + 1));
    println!(
        "{}",
        lines(
            &[1, 2],
            #[track_caller]
            |value: &u8| {
                println!("{}", Location::caller());
                *value as u32
            }
        )
    );
    let seen = #[track_caller]
    |value: &u8| {
        println!("seen {}", Location::caller());
        *value as u32
    };
    println!("{}", [3].iter().map(&seen).sum::<u32>());
    println!("{}", lines(&[4], &seen));
    let big = #[track_caller]
    |value: &&u8| {
        println!("big {}", Location::caller());
        **value > 1
    };
    println!("{}", [1, 2].iter().filter(&big).count());
    println!("{:?}", kept(&[1, 2, 3], &big));
    println!("{}", [7].iter().map(shown()).sum::<u32>());
    println!("{}", lines(&[8], shown()));
}
