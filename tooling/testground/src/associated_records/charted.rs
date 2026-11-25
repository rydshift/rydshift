//! Trait objects of the crate's at an associated type generic over a parameter of its own,
//! crossing a forwarded requirement either way, whose methods take a `&mut` of hash maps and of
//! ordered sets of it in a vector and of a tree of vectors of it: the changes the method makes
//! through what it takes, a map, a set and a vector it puts in and then changes among them, each
//! kept as the other side holds the places.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Debug;

trait Charter<P> {
    fn chart(&self, charts: &mut Vec<HashMap<u8, P>>, part: P, more: P);

    fn file(&self, files: &mut BTreeMap<u8, Vec<P>>, part: P, more: P);

    fn sort(&self, sets: &mut Vec<BTreeSet<P>>, part: P, more: P)
    where
        P: Ord;
}

struct Plain;

impl<P: Debug> Charter<P> for Plain {
    fn chart(&self, charts: &mut Vec<HashMap<u8, P>>, part: P, more: P) {
        if let Some(first) = charts.first_mut() {
            first.insert(1, part);
            first.remove(&0);
        }
        charts.push(HashMap::new());
        if let Some(last) = charts.last_mut() {
            last.insert(9, more);
        }
    }

    fn file(&self, files: &mut BTreeMap<u8, Vec<P>>, part: P, more: P) {
        files.entry(1).or_default().push(part);
        files.remove(&0);
        if let Some(last) = files.values_mut().next_back() {
            last.push(more);
            last.reverse();
        }
    }

    fn sort(&self, sets: &mut Vec<BTreeSet<P>>, part: P, more: P)
    where
        P: Ord,
    {
        if let Some(first) = sets.first_mut() {
            first.insert(part);
            first.pop_first();
        }
        sets.push(BTreeSet::new());
        if let Some(last) = sets.last_mut() {
            last.insert(more);
        }
    }
}

/// Each map's pairs in the order of their keys.
fn charted<P: Debug>(charts: &[HashMap<u8, P>]) -> String {
    let sorted: Vec<Vec<(&u8, &P)>> = charts
        .iter()
        .map(|chart| {
            let mut pairs: Vec<(&u8, &P)> = chart.iter().collect();
            pairs.sort_by_key(|(key, _)| **key);
            pairs
        })
        .collect();
    format!("{sorted:?}")
}

trait Filed: Debug {
    type Part: Debug + Clone + Ord;

    fn part(&self, mark: u8) -> Self::Part;

    fn filed(&self, charter: &dyn Charter<Self::Part>) -> String;

    fn charter(&self) -> Box<dyn Charter<Self::Part>>;
}

trait Filing {
    type Held<V>: Filed
    where
        V: Debug + Clone + Ord;

    fn hold<V: Debug + Clone + Ord>(&self, value: V) -> Self::Held<V>;
}

#[derive(Debug)]
struct Holder<V>(V);

impl<V: Debug + Clone + Ord> Filed for Holder<V> {
    type Part = (V, u8);

    fn part(&self, mark: u8) -> (V, u8) {
        (self.0.clone(), mark)
    }

    fn filed(&self, charter: &dyn Charter<(V, u8)>) -> String {
        let mut charts = vec![HashMap::from([(0, self.part(1)), (5, self.part(2))])];
        charter.chart(&mut charts, self.part(3), self.part(4));
        let mut files = BTreeMap::from([(0, vec![self.part(5)]), (4, Vec::new())]);
        charter.file(&mut files, self.part(6), self.part(7));
        let mut sets = vec![BTreeSet::from([self.part(8), self.part(9)])];
        charter.sort(&mut sets, self.part(10), self.part(11));
        format!("{} | {files:?} | {sets:?}", charted(&charts))
    }

    fn charter(&self) -> Box<dyn Charter<(V, u8)>> {
        Box::new(Plain)
    }
}

struct Holding;

impl Filing for Holding {
    type Held<V>
        = Holder<V>
    where
        V: Debug + Clone + Ord;

    fn hold<V: Debug + Clone + Ord>(&self, value: V) -> Holder<V> {
        Holder(value)
    }
}

fn filed<S: Filing>(filing: &S) -> String {
    let held = filing.hold("tab");
    let inside = held.filed(&Plain);
    let charter = held.charter();
    let mut charts = vec![HashMap::from([(0, held.part(12))]), HashMap::new()];
    charter.chart(&mut charts, held.part(13), held.part(14));
    if let Some(last) = charts.last_mut() {
        last.insert(2, held.part(15));
    }
    let mut files = BTreeMap::new();
    charter.file(&mut files, held.part(16), held.part(17));
    let mut sets = vec![BTreeSet::new()];
    charter.sort(&mut sets, held.part(18), held.part(19));
    format!("{inside} | {} | {files:?} | {sets:?}", charted(&charts))
}

pub(super) fn charted_places() {
    println!("{}", filed(&Holding));
}
