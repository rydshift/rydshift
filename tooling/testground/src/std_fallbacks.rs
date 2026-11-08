//! Covers: fixtures::std_drop_fallbacks, fixtures::std_drop_keyed.
//! What a method does not hand on, past what `discards` holds: a fallback, a closure owning a
//! value (called or not) handed to `map_or_else`, `unwrap_or_else`, `inspect`, `inspect_err`,
//! `is_ok_and`, `filter` and `Ordering::then_with`, and the drops that panic among them; and
//! what a keyed collection drops when a second entry for a key brings or replaces one.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::kit::{Brittle, owning};

fn some(name: &'static str) -> Option<Brittle> {
    Some(Brittle::quiet(name))
}

fn ok(name: &'static str) -> Result<Brittle, Brittle> {
    Ok(Brittle::quiet(name))
}

fn err(name: &'static str) -> Result<Brittle, Brittle> {
    Err(Brittle::quiet(name))
}

fn named(value: Option<Brittle>) -> &'static str {
    value.as_ref().map_or("none", |value| value.name)
}

fn closures() {
    let value = ok("map_or_else value").map_or_else(
        owning!("map_or_else fallback", |error| error),
        owning!("map_or_else map", |value| value),
    );
    println!("map_or_else gave {}", value.name);
    let value = ok("unwrap_or_else value")
        .unwrap_or_else(owning!("unwrap_or_else uncalled", |error| error));
    let recovered =
        err("unwrap_or_else error").unwrap_or_else(owning!("unwrap_or_else called", |error| {
            println!("recovering from {}", error.name);
            Brittle::quiet("unwrap_or_else recovered")
        }));
    println!("unwrap_or_else gave {} {}", value.name, recovered.name);
    let inspected = some("inspected").inspect(owning!("inspect", |value| println!(
        "inspecting {}",
        value.name
    )));
    let uninspected = None::<Brittle>.inspect(owning!("inspect uncalled", |value| println!(
        "inspecting {}",
        value.name
    )));
    println!("inspect gave {} {}", named(inspected), named(uninspected));
    let result = ok("result inspected").inspect(owning!("result inspect", |value| println!(
        "inspecting {}",
        value.name
    )));
    let error = ok("inspect_err value").inspect_err(owning!(
        "inspect_err uncalled",
        |error| println!("inspecting {}", error.name)
    ));
    println!("inspected ok {} {}", result.is_ok(), error.is_ok());
    let passed = ok("is_ok_and value")
        .is_ok_and(owning!("is_ok_and", |value| value.name.ends_with("value")));
    let failed = err("is_ok_and error").is_ok_and(owning!("is_ok_and uncalled", |value| value
        .name
        .ends_with("value")));
    let kept = some("filter by owning closure")
        .filter(owning!("filter predicate", |value| value.name.is_empty()));
    println!("is_ok_and {passed} {failed} filter {}", named(kept));
    let first = Ordering::Equal.then_with(owning!("then_with", || Ordering::Less));
    let second = Ordering::Greater.then_with(owning!("then_with uncalled", || Ordering::Less));
    println!("then_with gave {first:?} {second:?}");
}

#[derive(Debug)]
struct Keyed {
    held: Brittle,
    key: u8,
}

fn keyed(name: &'static str, key: u8) -> Keyed {
    Keyed {
        held: Brittle::quiet(name),
        key,
    }
}

impl PartialEq for Keyed {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Keyed {}

impl PartialOrd for Keyed {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Keyed {
    fn cmp(&self, other: &Self) -> Ordering {
        self.key.cmp(&other.key)
    }
}

impl std::hash::Hash for Keyed {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

fn named_keyed(value: Option<&Keyed>) -> &'static str {
    value.map_or("none", |value| value.held.name)
}

fn trees() {
    let mut tree = BTreeMap::new();
    tree.insert(keyed("tree key", 1), keyed("tree value", 1));
    let replaced = tree.insert(keyed("tree second key", 1), keyed("tree second value", 1));
    println!("tree insert gave back {}", named_keyed(replaced.as_ref()));
    drop(replaced);
    drop(tree.entry(keyed("tree entry key", 1)));
    let removed = tree.remove(&keyed("tree probe", 1));
    println!("tree remove gave {}", named_keyed(removed.as_ref()));
    drop(removed);
    let mut set = BTreeSet::new();
    set.insert(keyed("tree set first", 2));
    let added = set.insert(keyed("tree set second", 2));
    set.extend([keyed("tree set extended", 2), keyed("tree set new", 3)]);
    let mut other = BTreeSet::from([
        keyed("tree set appended", 3),
        keyed("tree set appended new", 4),
    ]);
    set.append(&mut other);
    println!("tree set added {added} holds {}", set.len());
    drop(set);
    let tree = BTreeMap::from([
        (keyed("keys key a", 1), keyed("keys value a", 1)),
        (keyed("keys key b", 2), keyed("keys value b", 2)),
    ]);
    let keys: Vec<Keyed> = tree.into_keys().collect();
    println!("into_keys gave {}", keys.len());
    drop(keys);
    let tree = BTreeMap::from([(keyed("values key a", 1), keyed("values value a", 1))]);
    let values: Vec<Keyed> = tree.into_values().collect();
    println!("into_values gave {}", values.len());
}

fn hashed() {
    let mut map = HashMap::new();
    map.insert(keyed("map key", 1), keyed("map value", 1));
    let replaced = map.insert(keyed("map second key", 1), keyed("map second value", 1));
    println!("map insert gave back {}", named_keyed(replaced.as_ref()));
    drop(replaced);
    drop(map.entry(keyed("map entry key", 1)));
    let entry = map
        .entry(keyed("insert_entry key", 1))
        .insert_entry(keyed("insert_entry value", 1));
    println!("insert_entry holds {}", entry.get().held.name);
    let removed = map.remove(&keyed("map probe", 1));
    println!("map remove gave {}", named_keyed(removed.as_ref()));
    drop(removed);
    let mut set = HashSet::new();
    set.insert(keyed("hash set first", 2));
    let added = set.insert(keyed("hash set second", 2));
    set.extend([keyed("hash set extended", 2)]);
    println!("hash set added {added} holds {}", set.len());
}

pub fn main() {
    closures();
    trees();
    hashed();
}

pub fn panic_case_or_unused() {
    let _either = some("or first kept").or(Some(Brittle::panicking("or unused panics")));
}

pub fn panic_case_ok_or_unused() {
    let _result = some("ok_or value kept").ok_or(Brittle::panicking("ok_or unused panics"));
}

pub fn panic_case_map_or_closure() {
    let _value = some("map_or value handed")
        .map_or(Brittle::quiet("map_or fallback held"), |_value| {
            panic!("map_or closure panics")
        });
}

#[expect(
    clippy::map_or_identity,
    reason = "the drop of the fallback `map_or` does not need"
)]
pub fn panic_case_map_or_unused() {
    let _value = some("map_or value mapped")
        .map_or(Brittle::panicking("map_or unused panics"), |value| value);
}

pub fn panic_case_filter_predicate() {
    let _kept = some("filter value held")
        .filter(owning!("filter predicate panicking", |_value| panic!(
            "filter predicate panics"
        )));
}

pub fn panic_case_xor_both() {
    let _none = Some(Brittle::panicking("xor first panics")).xor(some("xor second dropped"));
}

pub fn panic_case_unwrap_or_else_closure() {
    let _value = err("unwrap_or_else error handed")
        .unwrap_or_else(owning!("unwrap_or_else panicking", |_error| panic!(
            "unwrap_or_else closure panics"
        )));
}

pub fn panic_case_map_or_else_map() {
    let _value = ok("map_or_else value handed").map_or_else(
        owning!("map_or_else fallback held", |error| error),
        owning!("map_or_else map panicking", |_value| -> Brittle {
            panic!("map_or_else map panics")
        }),
    );
}

pub fn panic_case_then_with() {
    let _order = Ordering::Equal.then_with(owning!("then_with panicking", || -> Ordering {
        panic!("then_with panics")
    }));
}

pub fn panic_case_tree_insert_key() {
    let mut tree = BTreeMap::new();
    tree.insert(keyed("tree held key", 1), keyed("tree held value", 1));
    let second = Keyed {
        held: Brittle::panicking("tree second key panics"),
        key: 1,
    };
    let _replaced = tree.insert(second, keyed("tree replacing value", 1));
}

pub fn panic_case_set_insert_duplicate() {
    let mut set = BTreeSet::new();
    set.insert(keyed("tree set held", 2));
    set.insert(Keyed {
        held: Brittle::panicking("tree set duplicate panics"),
        key: 2,
    });
}

pub fn panic_case_map_insert_key() {
    let mut map = HashMap::new();
    map.insert(keyed("map held key", 1), keyed("map held value", 1));
    let second = Keyed {
        held: Brittle::panicking("map second key panics"),
        key: 1,
    };
    let _replaced = map.insert(second, keyed("map replacing value", 1));
}
