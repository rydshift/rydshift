//! A `TypeId`'s `Debug`, order and hash, which Rust's has of rustc's hash of the type: of
//! primitives, standard types, text, and a panic's payloads, which the runtime makes; directly,
//! through generic code bound by `Any`, `Ord` and `Hash`, and in hashed and ordered collections.
//! The hash of a type of this crate folds in the crate's `-C metadata`, which differs from one
//! build of it to another, so those are compared, and their text measured, alone.

use std::any::{Any, TypeId};
use std::collections::{BTreeSet, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};

pub struct Marker;

pub struct Wrapped<T>(pub T);

fn identity_of<T: Any>(_value: &T) -> TypeId {
    TypeId::of::<T>()
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn least<T: Ord + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().min()
}

pub fn main() {
    let identities = [
        TypeId::of::<u8>(),
        TypeId::of::<i64>(),
        TypeId::of::<char>(),
        TypeId::of::<&'static str>(),
        TypeId::of::<String>(),
        TypeId::of::<Vec<u8>>(),
        TypeId::of::<Option<String>>(),
        TypeId::of::<[u16; 3]>(),
        TypeId::of::<(u8, char)>(),
    ];
    for identity in &identities {
        println!(
            "{identity:?} {identity:#?} [{identity:>60?}] {}",
            hashed(identity)
        );
    }
    println!(
        "{:?}",
        identity_of(&Wrapped(3u8)) == TypeId::of::<Wrapped<u8>>()
    );
    println!(
        "{:?}",
        identity_of(&Wrapped(3u8)) == TypeId::of::<Wrapped<u16>>()
    );
    let own = [
        TypeId::of::<Marker>(),
        TypeId::of::<Wrapped<String>>(),
        TypeId::of::<Vec<Marker>>(),
    ];
    for identity in &own {
        println!(
            "{} {} {}",
            format!("{identity:?}").len(),
            own.iter().filter(|other| *other == identity).count(),
            *identity == identity_of(&Marker)
        );
    }

    let mut sorted = identities.to_vec();
    sorted.sort();
    for identity in &sorted {
        println!("sorted {identity:?}");
    }
    for pair in identities.windows(2) {
        if let [first, second] = pair {
            println!("{:?} {:?}", first.cmp(second), first.partial_cmp(second));
        }
    }
    println!("least {:?}", least(&identities));

    let ordered: BTreeSet<TypeId> = identities.iter().copied().collect();
    println!("{ordered:?}");
    let mut seen = HashSet::new();
    for identity in identities.iter().chain(&identities) {
        seen.insert(*identity);
    }
    println!("{}", seen.len());

    let literal = std::panic::catch_unwind(|| panic!("plain")).err();
    let formatted = std::panic::catch_unwind(|| panic!("formatted {}", 3)).err();
    for payload in [literal, formatted].into_iter().flatten() {
        let identity = (*payload).type_id();
        println!(
            "{identity:?} {} {}",
            identity == TypeId::of::<&'static str>(),
            identity == TypeId::of::<String>()
        );
    }
}
