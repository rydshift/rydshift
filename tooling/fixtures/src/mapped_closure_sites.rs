//! The line of the library an iterator's `map` calls a `#[track_caller]` closure from: each of
//! its methods its own, and the function trait's for a function; and such a closure that owns what
//! it captured, cloned and dropped with the map.

use std::panic::Location;

fn twice<Call: FnMut(u8) -> u32 + Clone>(values: &[u8], call: Call) {
    let mapped = values.iter().copied().map(call);
    println!("{}", mapped.clone().count());
    println!("{:?}", mapped.rev().collect::<Vec<_>>());
}
#[track_caller]
fn item(value: u8) -> u32 {
    println!("item {value} {}", Location::caller());
    1
}

struct Dropped(u8);
impl Clone for Dropped {
    fn clone(&self) -> Dropped {
        println!("clone {}", self.0);
        Dropped(self.0 + 1)
    }
}
impl Drop for Dropped {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[expect(
    clippy::double_ended_iterator_last,
    reason = "`last` is what calls the closure for each item"
)]
#[expect(
    clippy::manual_inspect,
    reason = "`map` is what calls the tracked closure"
)]
#[expect(clippy::map_clone, reason = "a map under another is what is zipped")]
#[expect(
    clippy::unnecessary_fold,
    reason = "`fold` is what steps the mapped iterator"
)]
pub fn main() {
    let tracked = #[track_caller]
    |value: u8| {
        println!("{value} {}", Location::caller());
        value as u32
    };
    let values = [1_u8, 2, 3];
    println!("next {:?}", values.into_iter().map(tracked).next());
    println!("back {:?}", values.into_iter().map(tracked).next_back());
    println!(
        "fold {}",
        values
            .into_iter()
            .map(tracked)
            .fold(0, |sum, value| sum + value)
    );
    println!(
        "rfold {}",
        values
            .into_iter()
            .map(tracked)
            .rfold(0, |sum, value| sum + value)
    );
    println!(
        "try {:?}",
        values
            .into_iter()
            .map(tracked)
            .try_fold(0_u32, |sum, value| sum.checked_add(value))
    );
    println!(
        "rtry {:?}",
        values
            .into_iter()
            .map(tracked)
            .try_rfold(0_u32, |sum, value| sum.checked_add(value))
    );
    println!(
        "zip {:?}",
        values
            .iter()
            .map(|value| *value)
            .map(tracked)
            .zip(values.iter())
            .next()
    );
    println!(
        "vec {:?}",
        values.into_iter().map(tracked).collect::<Vec<_>>()
    );
    println!("item {}", values.into_iter().map(item).sum::<u32>());
    println!("item {:?}", values.into_iter().map(item).next());
    let owned = String::from("held");
    let holding = #[track_caller]
    move |value: u8| {
        println!("{owned} {value} {}", Location::caller());
        value as u32
    };
    let kept = values.into_iter().map(holding.clone());
    println!("{:?}", kept.clone().max());
    println!("{:?}", kept.last());
    twice(&values, tracked);
    twice(&values, holding);
    twice(&values, item);
    let mut total = 0;
    println!(
        "{:?}",
        values
            .into_iter()
            .map(
                #[track_caller]
                |value| {
                    total += value;
                    println!("{total} {}", Location::caller());
                    value
                }
            )
            .min()
    );
    for value in values.into_iter().map(tracked) {
        println!("loop {value}");
    }
    let chained: u32 = values
        .into_iter()
        .map(tracked)
        .filter(|value| *value > 1)
        .map(
            #[track_caller]
            |value| {
                println!("chained {}", Location::caller());
                value
            },
        )
        .sum();
    println!("{chained}");
    let dropped = Dropped(1);
    let mut count = 0;
    let dropping = #[track_caller]
    move |value: u8| {
        count += value;
        println!("{} {count} {}", dropped.0, Location::caller());
        count
    };
    let mut first = values.into_iter().map(dropping);
    println!("{:?}", first.next());
    let second = first.clone();
    println!("{:?}", first.next());
    println!("{:?}", second.collect::<Vec<_>>());
    drop(first);
    println!("{:?}", values.iter().cloned().zip(values.iter()).last());
}
