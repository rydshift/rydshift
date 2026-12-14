//! A hash map or set as its table is, its hasher first, then the size of an entry and how many
//! buckets the table has as `u64`s, its length as a `u32`, and how the table places its entries:
//! - in the order they were inserted, which a table of `RandomState` does on either side: each
//!   entry, in that order, after its hash where the side that writes it keeps one;
//! - where their hashes put them: the control byte of each bucket, then the entries of the full
//!   ones, in order.
//!
//! The table made again from that grows, iterates and probes as the one it is of does, and no key
//! is hashed or compared to make it: a side that keeps no hash of a key keeps none because the
//! standard library alone hashes it, which the program cannot see.

use crate::__rydshift_extern_std::collections::{HashMap, HashSet};
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::hash::RandomState;
use crate::__rydshift_extern_std::mem::size_of;
use crate::__rydshift_extern_std::vec::Vec;

use super::cells::Walker;
use super::forget::Forget;
use super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_length};

/// The entries come in the order they were inserted, with no hash.
const INSERTED: u8 = 0;
/// The entries come in the order they were inserted, each after its hash.
const HASHED: u8 = 1;
/// The entries are where their hashes put them.
const PLACED: u8 = 2;

/// The control byte of a bucket no entry was ever in, and of one an entry was taken out of.
const EMPTY: u8 = 0xff;
const DELETED: u8 = 0x80;

impl Encode for RandomState {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let (k0, k1) = self.rydshift_keys();
        k0.encode(output)?;
        k1.encode(output)
    }
}

impl Decode for RandomState {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let k0 = u64::decode(input)?;
        let k1 = u64::decode(input)?;
        Ok(RandomState::rydshift_from_keys(k0, k1))
    }
}

impl Give for RandomState {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }
}

impl Forget for RandomState {
    fn forget(self) {}
}

/// How a table of entries of one size is laid out: how many buckets it has, and the hash of each
/// entry or the control byte of each bucket.
struct Table {
    entry: usize,
    length: usize,
    buckets: usize,
    places: Places,
}

enum Places {
    Hashed(Vec<u64>),
    Placed(Vec<u8>),
}

impl Table {
    /// The table of a collection of `length` entries of type `Entry`.
    fn of<Entry>(
        length: usize,
        buckets: usize,
        hashes: Option<impl Iterator<Item = u64>>,
        tags: impl Iterator<Item = u8>,
    ) -> Table {
        Table {
            entry: size_of::<Entry>(),
            length,
            buckets,
            places: match hashes {
                Some(hashes) => Places::Hashed(hashes.collect()),
                None => Places::Placed(tags.collect()),
            },
        }
    }

    fn of_map<Key, Value, State>(map: &HashMap<Key, Value, State>) -> Table {
        let (hashes, tags) = (map.rydshift_hashes(), map.rydshift_tags());
        Table::of::<(Key, Value)>(map.len(), map.rydshift_buckets(), hashes, tags)
    }

    fn of_set<Element, State>(set: &HashSet<Element, State>) -> Table {
        let (hashes, tags) = (set.rydshift_hashes(), set.rydshift_tags());
        Table::of::<(Element, ())>(set.len(), set.rydshift_buckets(), hashes, tags)
    }

    /// Writes the table, each of `entries`, in the order the collection iterates, as `entry`
    /// writes one.
    fn encode<Entry>(
        self,
        mut entries: impl Iterator<Item = Entry>,
        output: &mut Vec<u8>,
        mut entry: impl FnMut(Entry, &mut Vec<u8>) -> Result<(), TooLong>,
    ) -> Result<(), TooLong> {
        let wide = |count: usize| u64::try_from(count).map_err(|_| TooLong(count));
        wide(self.entry)?.encode(output)?;
        wide(self.buckets)?.encode(output)?;
        encode_length(self.length, output)?;
        match self.places {
            Places::Hashed(hashes) => {
                HASHED.encode(output)?;
                hashes
                    .into_iter()
                    .zip(entries)
                    .try_for_each(|(hash, held)| {
                        hash.encode(output)?;
                        entry(held, output)
                    })
            }
            Places::Placed(tags) => {
                PLACED.encode(output)?;
                output.extend_from_slice(&tags);
                entries.try_for_each(|held| entry(held, output))
            }
        }
    }
}

/// Reads a map as its codec does, its hasher as `state` reads it, each key as `key` reads one and
/// each value as `value` does.
pub fn take_hash_map<Key, Value, State>(
    input: &mut Input<'_>,
    state: impl FnOnce(&mut Input<'_>) -> Result<State, Malformed>,
    mut key: impl FnMut(&mut Input<'_>) -> Result<Key, Malformed>,
    mut value: impl FnMut(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<HashMap<Key, Value, State>, Malformed> {
    let state = state(input)?;
    // The host's size of an entry, which this side knows as its own.
    let _entry = u64::decode(input)?;
    let buckets = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Table)?;
    let length = input.length()?;
    let mut map = HashMap::rydshift_with_buckets(state, buckets).ok_or(Malformed::Table)?;
    let fits = |placed: bool| {
        if placed {
            Ok(())
        } else {
            Err(Malformed::Table)
        }
    };
    match u8::decode(input)? {
        INSERTED => {
            for _ in 0..length {
                let held = key(input)?;
                let paired = value(input)?;
                fits(map.rydshift_place_hashed(held, paired))?;
            }
        }
        HASHED => {
            for _ in 0..length {
                let hash = u64::decode(input)?;
                let held = key(input)?;
                let paired = value(input)?;
                fits(map.rydshift_place(hash, held, paired))?;
            }
        }
        PLACED => {
            for (index, tag) in input.take(buckets)?.iter().copied().enumerate() {
                match tag {
                    EMPTY => {}
                    DELETED => fits(map.rydshift_leave(index))?,
                    _ => {
                        let held = key(input)?;
                        let paired = value(input)?;
                        fits(map.rydshift_fill(index, tag, held, paired))?;
                    }
                }
            }
        }
        kind => return Err(Malformed::Tag(kind)),
    }
    if map.len() == length {
        Ok(map)
    } else {
        Err(Malformed::Table)
    }
}

/// Reads a set as its codec does, its hasher as `state` reads it and each element as `element`
/// reads one.
pub fn take_hash_set<Element, State>(
    input: &mut Input<'_>,
    state: impl FnOnce(&mut Input<'_>) -> Result<State, Malformed>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<HashSet<Element, State>, Malformed> {
    take_hash_map(input, state, element, |_| Ok(())).map(HashSet::rydshift_of)
}

/// Writes `map`, given back, its hasher moved into what `state` writes of it, each key into what
/// `key` does and each value into what `value` does.
pub fn give_hash_map<Key, Value, State>(
    mut map: HashMap<Key, Value, State>,
    output: &mut Vec<u8>,
    state: impl FnOnce(State, &mut Vec<u8>) -> Result<(), TooLong>,
    mut key: impl FnMut(Key, &mut Vec<u8>) -> Result<(), TooLong>,
    mut value: impl FnMut(Value, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    let table = Table::of_map(&map);
    let entries: Vec<(Key, Value)> = map.drain().collect();
    state(map.rydshift_state(), output)?;
    table.encode(entries.into_iter(), output, |(held, paired), output| {
        key(held, output)?;
        value(paired, output)
    })
}

/// Writes `set`, given back, its hasher moved into what `state` writes of it and each element into
/// what `element` does.
pub fn give_hash_set<Element, State>(
    mut set: HashSet<Element, State>,
    output: &mut Vec<u8>,
    state: impl FnOnce(State, &mut Vec<u8>) -> Result<(), TooLong>,
    element: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    let table = Table::of_set(&set);
    let elements: Vec<Element> = set.drain().collect();
    state(set.rydshift_state(), output)?;
    table.encode(elements.into_iter(), output, element)
}

impl<Key: Encode, Value: Encode, State: Encode> Encode for HashMap<Key, Value, State> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.hasher().encode(output)?;
        Table::of_map(self).encode(self.iter(), output, |(key, value), output| {
            key.encode(output)?;
            value.encode(output)
        })
    }
}

impl<Key: Decode, Value: Decode, State: Decode> Decode for HashMap<Key, Value, State> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_hash_map(input, State::decode, Key::decode, Value::decode)
    }
}

impl<Key: Give, Value: Give, State: Give> Give for HashMap<Key, Value, State> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_hash_map(self, output, State::give, Key::give, Value::give)
    }
}

impl<Key: Forget, Value: Forget, State: Forget> Forget for HashMap<Key, Value, State> {
    fn forget(mut self) {
        self.drain().for_each(|(key, value)| {
            key.forget();
            value.forget();
        });
        self.rydshift_state().forget();
    }

    fn walk(&self, walker: &mut Walker) {
        walker.visit(self.hasher());
        self.iter().for_each(|(key, value)| {
            walker.visit(key);
            walker.visit(value);
        });
    }
}

impl<Element: Encode, State: Encode> Encode for HashSet<Element, State> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.hasher().encode(output)?;
        Table::of_set(self).encode(self.iter(), output, |element, output| {
            element.encode(output)
        })
    }
}

impl<Element: Decode, State: Decode> Decode for HashSet<Element, State> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_hash_set(input, State::decode, Element::decode)
    }
}

impl<Element: Give, State: Give> Give for HashSet<Element, State> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_hash_set(self, output, State::give, Element::give)
    }
}

impl<Element: Forget, State: Forget> Forget for HashSet<Element, State> {
    fn forget(mut self) {
        self.drain().for_each(Forget::forget);
        self.rydshift_state().forget();
    }

    fn walk(&self, walker: &mut Walker) {
        walker.visit(self.hasher());
        self.iter().for_each(|element| walker.visit(element));
    }
}
