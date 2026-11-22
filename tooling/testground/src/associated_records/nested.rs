//! Trait objects of the crate's at an associated type generic over a parameter of its own,
//! crossing a forwarded requirement either way, whose methods take a `&mut` of vectors nested in a
//! vector and of a vector of a struct of the crate's holding one, and give back a `&mut` of an
//! inner vector: the changes the method makes through what it takes, one bounded by `Clone` of its
//! own among them and one that then panics, the change kept as the panic unwinds, an inner vector
//! the method puts in the outer one and then changes among them, and those its caller makes
//! through what it gives back, each kept as the other side holds the places.

use std::fmt::Debug;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[derive(Debug)]
struct Shelf<P>(Vec<P>, u8);

trait Sorter<P> {
    fn nest(&self, rows: &mut Vec<Vec<P>>, part: P);

    fn doubled(&self, rows: &mut Vec<Vec<P>>)
    where
        P: Clone;

    fn row<'rows>(&self, rows: &'rows mut Vec<Vec<P>>) -> Option<&'rows mut Vec<P>>;

    fn shelve(&self, shelves: &mut Vec<Shelf<P>>, part: P);

    fn spill(&self, rows: &mut Vec<Vec<P>>, part: P);
}

struct Plain;

impl<P: Debug> Sorter<P> for Plain {
    fn nest(&self, rows: &mut Vec<Vec<P>>, part: P) {
        match rows.first_mut() {
            Some(first) => first.push(part),
            None => rows.push(vec![part]),
        }
        rows.push(Vec::new());
        let last = rows.len() - 1;
        rows.swap(0, last);
    }

    fn doubled(&self, rows: &mut Vec<Vec<P>>)
    where
        P: Clone,
    {
        let copied: Vec<Vec<P>> = rows.iter().filter(|row| !row.is_empty()).cloned().collect();
        rows.extend(copied);
        rows.reverse();
        if let Some(first) = rows.first_mut() {
            first.truncate(1);
        }
    }

    fn row<'rows>(&self, rows: &'rows mut Vec<Vec<P>>) -> Option<&'rows mut Vec<P>> {
        rows.retain(|row| !row.is_empty());
        rows.first_mut()
    }

    fn shelve(&self, shelves: &mut Vec<Shelf<P>>, part: P) {
        if let Some(first) = shelves.first_mut() {
            first.0.push(part);
            first.1 += 1;
        }
        shelves.push(Shelf(Vec::new(), 7));
        if let Some(last) = shelves.last_mut() {
            last.1 *= 2;
        }
    }

    fn spill(&self, rows: &mut Vec<Vec<P>>, part: P) {
        rows.push(vec![part]);
        if let Some(first) = rows.first_mut() {
            first.clear();
        }
        assert!(rows.is_empty(), "spilled into {} rows", rows.len());
    }
}

trait Sorted: Debug {
    type Part: Debug + Clone;

    fn part(&self, mark: u8) -> Self::Part;

    fn sorted(&self, sorter: &dyn Sorter<Self::Part>) -> String;

    fn sorter(&self) -> Box<dyn Sorter<Self::Part>>;
}

trait Sorting {
    type Held<V>: Sorted
    where
        V: Debug + Clone;

    fn hold<V: Debug + Clone>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Holder<V>(V);

impl<V: Debug + Clone> Sorted for Holder<V> {
    type Part = (V, u8);

    fn part(&self, mark: u8) -> (V, u8) {
        (self.0.clone(), mark)
    }

    fn sorted(&self, sorter: &dyn Sorter<(V, u8)>) -> String {
        let mut rows = vec![vec![self.part(1)]];
        sorter.nest(&mut rows, self.part(2));
        let nested = format!("{rows:?}");
        sorter.doubled(&mut rows);
        let doubled = format!("{rows:?}");
        if let Some(row) = sorter.row(&mut rows) {
            row.push(self.part(3));
            row.insert(0, self.part(4));
        }
        let rowed = format!("{rows:?}");
        let mut shelves = vec![Shelf(vec![self.part(5)], 1)];
        sorter.shelve(&mut shelves, self.part(6));
        let caught = catch_unwind(AssertUnwindSafe(|| sorter.spill(&mut rows, self.part(7))));
        format!(
            "{nested} | {doubled} | {rowed} | {shelves:?} | {} {rows:?}",
            caught.is_err()
        )
    }

    fn sorter(&self) -> Box<dyn Sorter<(V, u8)>> {
        Box::new(Plain)
    }
}

struct Holding;

impl Sorting for Holding {
    type Held<V>
        = Holder<V>
    where
        V: Debug + Clone;

    fn hold<V: Debug + Clone>(&self, value: V) -> Holder<V> {
        Holder(value)
    }
}

fn sorted<S: Sorting>(sorting: &S) -> String {
    let held = sorting.hold("peg");
    let inside = held.sorted(&Plain);
    let sorter = held.sorter();
    let mut rows = vec![Vec::new(), vec![held.part(8)]];
    sorter.nest(&mut rows, held.part(9));
    sorter.doubled(&mut rows);
    let doubled = format!("{rows:?}");
    if let Some(row) = sorter.row(&mut rows) {
        row.push(held.part(10));
        row.swap(0, 1);
    }
    let rowed = format!("{rows:?}");
    let mut shelves = vec![Shelf(Vec::new(), 2), Shelf(vec![held.part(11)], 3)];
    sorter.shelve(&mut shelves, held.part(12));
    let caught = catch_unwind(AssertUnwindSafe(|| sorter.spill(&mut rows, held.part(13))));
    format!(
        "{inside} | {doubled} | {rowed} | {shelves:?} | {} {rows:?}",
        caught.is_err()
    )
}

pub(super) fn nested_places() {
    println!("{}", sorted(&Holding));
}
