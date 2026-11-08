//! Standard-library forwarding calls hand tracked trait impls the library location of the call.

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::panic::Location;

struct Tracked(&'static str);

impl Clone for Tracked {
    #[track_caller]
    fn clone(&self) -> Self {
        println!("{} clone at {}", self.0, Location::caller());
        Self(self.0)
    }
}

impl PartialEq for Tracked {
    #[track_caller]
    fn eq(&self, other: &Self) -> bool {
        println!("{} eq at {}", self.0, Location::caller());
        self.0 == other.0
    }
}

impl Eq for Tracked {}

#[expect(
    clippy::non_canonical_partial_ord_impl,
    reason = "the fixture prints where the standard library calls its own `partial_cmp`"
)]
impl PartialOrd for Tracked {
    #[track_caller]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        println!("{} partial_cmp at {}", self.0, Location::caller());
        Some(self.cmp(other))
    }
}

impl Ord for Tracked {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(other.0)
    }
}

struct Values;

impl Clone for Values {
    #[track_caller]
    fn clone(&self) -> Self {
        println!("iterator clone at {}", Location::caller());
        Self
    }
}

impl Iterator for Values {
    type Item = Tracked;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}

impl DoubleEndedIterator for Values {
    fn next_back(&mut self) -> Option<Self::Item> {
        None
    }
}

fn wrapper_sites() {
    let _boxed = Box::new(Tracked("box")).clone();
    let _ok =
        Result::<Tracked, Tracked>::Ok(Tracked("result ok")).partial_cmp(&Ok(Tracked("result ok")));
    let _error = Result::<Tracked, Tracked>::Err(Tracked("result err"))
        .partial_cmp(&Err(Tracked("result err")));
    let _vector = vec![Tracked("vec clone")].clone();
    let boxed_slice: Box<[Tracked]> = vec![Tracked("slice clone")].into_boxed_slice();
    let _slice = boxed_slice.clone();
    let _equal = vec![Tracked("slice eq")] == vec![Tracked("slice eq")];
    let mut set = BTreeSet::new();
    let query = Tracked("btree set");
    let _stored = set.get_or_insert_with(&query, |_| Tracked("btree set"));
}

fn owned_iterator_sites() {
    let _vector = vec![Tracked("vec into iter")].into_iter().clone();
    let _array = [Tracked("array into iter")].into_iter().clone();
    let _option = Some(Tracked("option into iter")).into_iter().clone();
    let _result = Result::<Tracked, ()>::Ok(Tracked("result into iter"))
        .into_iter()
        .clone();
}

fn adapter_sites() {
    let mapped = Values.map({
        let capture = Tracked("map closure");
        move |value| {
            let _held = &capture;
            value
        }
    });
    let _mapped = mapped.clone();
    let filtered = Values.filter({
        let capture = Tracked("filter closure");
        move |_| {
            let _held = &capture;
            true
        }
    });
    let _filtered = filtered.clone();
    let filtered_map = Values.filter_map({
        let capture = Tracked("filter map closure");
        move |value| {
            let _held = &capture;
            Some(value)
        }
    });
    let _filtered_map = filtered_map.clone();
    let taken = Values.take_while({
        let capture = Tracked("take while closure");
        move |_| {
            let _held = &capture;
            true
        }
    });
    let _taken = taken.clone();
    let skipped = Values.skip_while({
        let capture = Tracked("skip while closure");
        move |_| {
            let _held = &capture;
            true
        }
    });
    let _skipped = skipped.clone();
    let mapped_while = Values.map_while({
        let capture = Tracked("map while closure");
        move |value| {
            let _held = &capture;
            Some(value)
        }
    });
    let _mapped_while = mapped_while.clone();
    let scanned = Values.scan(Tracked("scan state"), {
        let capture = Tracked("scan closure");
        move |_, value| {
            let _held = &capture;
            Some(value)
        }
    });
    let _scanned = scanned.clone();
    let inspected = Values.inspect({
        let capture = Tracked("inspect closure");
        move |_| {
            let _held = &capture;
        }
    });
    let _inspected = inspected.clone();
    let successors = std::iter::successors(Some(Tracked("successors value")), {
        let capture = Tracked("successors closure");
        move |_| {
            let _held = &capture;
            None
        }
    });
    let _successors = successors.clone();
    let from_fn = std::iter::from_fn({
        let capture = Tracked("from fn closure");
        move || {
            let _held = &capture;
            None::<Tracked>
        }
    });
    let _from_fn = from_fn.clone();
}

pub fn main() {
    wrapper_sites();
    owned_iterator_sites();
    adapter_sites();
}
