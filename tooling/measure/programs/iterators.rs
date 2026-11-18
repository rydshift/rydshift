//! Iterators through generic code: chains of adapters over an impl of the program's, its own of
//! provided methods called through a bound, and iterators handed to a worker thread in a message,
//! what each adapter, each provided call and each message costs.

use std::sync::mpsc;
use std::thread;

/// Counts down from its start, writing its own `max` and `sum`, which a bound reaches.
#[derive(Clone)]
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let left = self.0.checked_sub(1)?;
        self.0 = left;
        Some(left)
    }

    fn max(self) -> Option<u32> {
        self.0.checked_sub(1)
    }

    fn sum<S: std::iter::Sum<u32>>(self) -> S {
        S::sum(std::iter::once(self.0.wrapping_mul(self.0.wrapping_sub(1)) / 2))
    }
}

fn chained<I: Iterator<Item = u32>>(items: I) -> u32 {
    items
        .map(|value| value.wrapping_mul(3))
        .filter(|value| value % 2 == 1)
        .enumerate()
        .take_while(|(index, _)| *index < 5_000)
        .fold(0_u32, |sum, (_, value)| sum.wrapping_add(value))
}

fn provided<I: Iterator<Item = u32> + Clone>(items: I) -> u32 {
    let largest = items.clone().max().unwrap_or(0);
    let summed: u32 = items.clone().sum();
    let ordered = u32::from(items.clone().lt([1_u32, 2].into_iter()));
    let counted = u32::try_from(items.count()).unwrap_or(u32::MAX);
    largest
        .wrapping_add(summed)
        .wrapping_add(ordered)
        .wrapping_add(counted)
}

pub fn iterators_chained() -> u32 {
    (0..200_u32).fold(0, |total, round| {
        total.wrapping_add(chained(Countdown(2_000 + round)))
    })
}

pub fn iterators_provided() -> u32 {
    (0..200_u32).fold(0, |total, round| {
        total.wrapping_add(provided(Countdown(1_000 + round)))
    })
}

pub fn iterators_sent() -> u32 {
    let (sender, receiver) = mpsc::channel::<std::vec::IntoIter<u32>>();
    let worker = thread::spawn(move || {
        receiver
            .iter()
            .map(|items| items.fold(0_u32, u32::wrapping_add))
            .fold(0_u32, u32::wrapping_add)
    });
    for round in 0..200_u32 {
        let items: Vec<u32> = (0..500 + round).collect();
        if sender.send(items.into_iter()).is_err() {
            return 0;
        }
    }
    drop(sender);
    worker.join().unwrap_or(0)
}
