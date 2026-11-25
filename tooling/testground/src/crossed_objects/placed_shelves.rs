//! A trait object of the crate's naming a closure generic code takes as a function, whose methods
//! take a `&mut` of vectors of a struct of the crate's holding a vector of it, of maps of it and of
//! boxed trait objects naming it, and give back a `&mut` of a struct in one, crossing to generic
//! code and back, and such vectors handed to generic code itself: what each side changes in each
//! element, in place or by putting in an element it then changes, is the other's, and a place
//! read again after the other side changed it through what it gave back holds that change.

use std::collections::HashMap;

fn step(by: u8) -> impl Fn(u8) -> u8 + 'static {
    move |value| value.wrapping_add(by)
}

struct Shelf<F> {
    label: u8,
    items: Vec<F>,
}

trait Tally<F: Fn(u8) -> u8> {
    fn add(&mut self, function: F);

    fn total(&self, value: u8) -> u32;
}

struct Counter<F> {
    functions: Vec<F>,
    added: u32,
}

impl<F: Fn(u8) -> u8> Tally<F> for Counter<F> {
    fn add(&mut self, function: F) {
        self.functions.push(function);
        self.added += 100;
    }

    fn total(&self, value: u8) -> u32 {
        self.functions
            .iter()
            .map(|function| u32::from(function(value)))
            .sum::<u32>()
            + self.added
    }
}

fn counter<F: Fn(u8) -> u8 + 'static>(function: F) -> Box<dyn Tally<F>> {
    Box::new(Counter {
        functions: vec![function],
        added: 0,
    })
}

trait Stocker<F: Fn(u8) -> u8> {
    fn stock(&self, shelves: &mut Vec<Shelf<F>>, function: F, more: F);

    fn chart(&self, charts: &mut Vec<HashMap<u8, F>>, function: F, more: F);

    fn tally(&self, tallies: &mut Vec<Box<dyn Tally<F>>>, function: F, more: F);

    fn first<'shelves>(
        &self,
        shelves: &'shelves mut Vec<Shelf<F>>,
    ) -> Option<&'shelves mut Shelf<F>>;
}

struct Plain(u8);

impl<F: Fn(u8) -> u8 + 'static> Stocker<F> for Plain {
    fn stock(&self, shelves: &mut Vec<Shelf<F>>, function: F, more: F) {
        if let Some(first) = shelves.first_mut() {
            first.items.push(function);
            first.label += self.0;
        }
        shelves.push(Shelf {
            label: self.0,
            items: Vec::new(),
        });
        if let Some(last) = shelves.last_mut() {
            last.items.push(more);
            last.label += 1;
        }
    }

    fn chart(&self, charts: &mut Vec<HashMap<u8, F>>, function: F, more: F) {
        if let Some(first) = charts.first_mut() {
            first.insert(self.0, function);
            first.remove(&0);
        }
        charts.push(HashMap::new());
        if let Some(last) = charts.last_mut() {
            last.insert(self.0 + 1, more);
        }
    }

    fn tally(&self, tallies: &mut Vec<Box<dyn Tally<F>>>, function: F, more: F) {
        if let Some(first) = tallies.first_mut() {
            first.add(function);
        }
        tallies.push(Box::new(Counter {
            functions: Vec::new(),
            added: u32::from(self.0),
        }));
        if let Some(last) = tallies.last_mut() {
            last.add(more);
        }
    }

    fn first<'shelves>(
        &self,
        shelves: &'shelves mut Vec<Shelf<F>>,
    ) -> Option<&'shelves mut Shelf<F>> {
        shelves.retain(|shelf| !shelf.items.is_empty());
        shelves.first_mut()
    }
}

/// The label of each shelf and each of its functions applied to 1.
fn shelved<F: Fn(u8) -> u8>(shelves: &[Shelf<F>]) -> Vec<(u8, Vec<u8>)> {
    shelves
        .iter()
        .map(|shelf| {
            let applied = shelf.items.iter().map(|function| function(1)).collect();
            (shelf.label, applied)
        })
        .collect()
}

/// Each chart's keys with their functions applied to 2, in the keys' order.
fn charted<F: Fn(u8) -> u8>(charts: &[HashMap<u8, F>]) -> Vec<Vec<(u8, u8)>> {
    charts
        .iter()
        .map(|chart| {
            let mut pairs: Vec<(u8, u8)> = chart
                .iter()
                .map(|(key, function)| (*key, function(2)))
                .collect();
            pairs.sort_unstable();
            pairs
        })
        .collect()
}

fn tallied<F: Fn(u8) -> u8>(tallies: &[Box<dyn Tally<F>>]) -> Vec<u32> {
    tallies.iter().map(|tally| tally.total(3)).collect()
}

fn stocked<F: Fn(u8) -> u8>(
    stocker: &dyn Stocker<F>,
    shelves: &mut Vec<Shelf<F>>,
    function: F,
    more: F,
    last: F,
) {
    stocker.stock(shelves, function, more);
    if let Some(first) = stocker.first(shelves) {
        first.items.push(last);
        first.label += 100;
    }
    // What the shelves hold again here, after the object changed them through another path.
    println!("{:?}", shelved(shelves));
}

fn restocked<F: Fn(u8) -> u8>(shelves: &mut Vec<Shelf<F>>, function: F, more: F) {
    if let Some(first) = shelves.first_mut() {
        first.items.insert(0, function);
    }
    shelves.insert(
        0,
        Shelf {
            label: 50,
            items: Vec::new(),
        },
    );
    if let Some(first) = shelves.first_mut() {
        first.items.push(more);
    }
}

fn recharted<F: Fn(u8) -> u8>(charts: &mut Vec<HashMap<u8, F>>, function: F) {
    for chart in charts.iter_mut() {
        chart.retain(|key, _| key % 2 == 1);
    }
    charts.push(HashMap::new());
    if let Some(last) = charts.last_mut() {
        last.insert(41, function);
    }
}

fn retallied<F: Fn(u8) -> u8 + 'static>(
    tallies: &mut Vec<Box<dyn Tally<F>>>,
    function: F,
    more: F,
) {
    if let Some(first) = tallies.first_mut() {
        first.add(function);
    }
    tallies.push(counter(more));
    tallies.swap(0, 1);
}

fn made_stocker<F: Fn(u8) -> u8 + 'static>(by: u8) -> Box<dyn Stocker<F>> {
    Box::new(Plain(by))
}

pub(super) fn placed_shelves() {
    let plain = Plain(3);
    let mut shelves = vec![Shelf {
        label: 1,
        items: vec![step(1)],
    }];
    stocked(&plain, &mut shelves, step(2), step(3), step(4));
    println!("{:?}", shelved(&shelves));
    restocked(&mut shelves, step(5), step(6));
    if let Some(second) = shelves.get_mut(1) {
        second.items.push(step(7));
    }
    println!("{:?}", shelved(&shelves));

    let mut charts = vec![HashMap::from([(0, step(10)), (5, step(11))])];
    plain.chart(&mut charts, step(12), step(13));
    println!("{:?}", charted(&charts));
    recharted(&mut charts, step(14));
    if let Some(chart) = charts.first_mut() {
        chart.insert(7, step(15));
    }
    println!("{:?}", charted(&charts));

    let mut tallies = vec![counter(step(20))];
    plain.tally(&mut tallies, step(21), step(22));
    println!("{:?}", tallied(&tallies));
    retallied(&mut tallies, step(23), step(24));
    if let Some(last) = tallies.last_mut() {
        last.add(step(25));
    }
    println!("{:?}", tallied(&tallies));

    let made = made_stocker(8);
    made.stock(&mut shelves, step(30), step(31));
    if let Some(first) = made.first(&mut shelves) {
        first.items.push(step(32));
        first.items.swap(0, 1);
    }
    println!("{:?}", shelved(&shelves));
    made.chart(&mut charts, step(33), step(34));
    println!("{:?}", charted(&charts));
    made.tally(&mut tallies, step(35), step(36));
    println!("{:?}", tallied(&tallies));
}
