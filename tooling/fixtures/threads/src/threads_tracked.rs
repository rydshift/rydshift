//! A `#[track_caller]` closure a thread calls once it starts, spawned and scoped: the location it
//! reports is the standard library's line that calls it.

use std::panic::Location;

fn at(name: &str, location: &Location<'_>) {
    println!("{name} {location}");
}

/// A thread calls its closure once it starts.
fn threaded() {
    let started = std::thread::spawn(
        #[track_caller]
        || {
            at("started", Location::caller());
            7_u8
        },
    );
    println!("{:?}", started.join());
    std::thread::scope(|scope| {
        let scoped = scope.spawn(
            #[track_caller]
            || at("scoped", Location::caller()),
        );
        println!("{:?}", scoped.join());
    });
}

pub fn main() {
    threaded();
}
