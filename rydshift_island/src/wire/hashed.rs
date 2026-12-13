//! A hash map or set of the standard library's `RandomState`, and the state itself: the state's
//! keys, the room the collection has, from the island the size of an entry, whose table's room
//! follows it, its length as a `u32`, then each key and its value, or each element, in the order
//! it iterates. An island's tables keep such a collection's entries
//! in the order they were inserted, as a translated one keeps them, so its entries inserted
//! again in that order, with the same keys and room, are the same collection. Its keys are
//! hashed and compared by the standard library alone.

use crate::__rydshift_extern_std::collections::hash_map::Entry;
use crate::__rydshift_extern_std::collections::{HashMap, HashSet, TryReserveError};
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::hash::{Hash, RandomState};
use crate::__rydshift_extern_std::mem::size_of;
use crate::__rydshift_extern_std::vec::Vec;

use super::forget::Forget;
use super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_length};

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

/// What comes before a collection's entries of `Entry`: its state, its room, the size of an
/// entry and its length.
fn encode_room<Entry>(
    state: &RandomState,
    capacity: usize,
    length: usize,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    state.encode(output)?;
    u64::try_from(capacity)
        .map_err(|_| TooLong(capacity))?
        .encode(output)?;
    u64::try_from(size_of::<Entry>())
        .map_err(|_| TooLong(size_of::<Entry>()))?
        .encode(output)?;
    encode_length(length, output)
}

/// The state, the room and the length that come before a collection's entries: a room that does
/// not hold them is malformed.
fn decode_room(input: &mut Input<'_>) -> Result<(RandomState, usize, usize), Malformed> {
    let state = RandomState::decode(input)?;
    let capacity = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Capacity)?;
    let length = input.length()?;
    if length > capacity {
        return Err(Malformed::Capacity);
    }
    Ok((state, capacity, length))
}

/// Reads a map as its codec does, each value as `value` reads one.
pub fn take_hash_map<Key: Decode + Eq + Hash, Value>(
    input: &mut Input<'_>,
    mut value: impl FnMut(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<HashMap<Key, Value, RandomState>, Malformed> {
    let (state, capacity, length) = decode_room(input)?;
    let mut map = HashMap::with_hasher(state);
    made_room(map.try_reserve(capacity), || map.capacity(), capacity)?;
    for _ in 0..length {
        let key = Key::decode(input)?;
        let held = value(input)?;
        match map.entry(key) {
            Entry::Occupied(_) => return Err(Malformed::Repeated),
            Entry::Vacant(vacant) => {
                vacant.insert(held);
            }
        }
    }
    Ok(map)
}

/// Writes `map`, given back: its keys are compared and hashed by the standard library alone, so
/// each is written as it encodes, and its values move into what `give` writes.
pub fn give_hash_map<Key: Encode, Value>(
    map: HashMap<Key, Value, RandomState>,
    output: &mut Vec<u8>,
    mut give: impl FnMut(Value, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    encode_room::<(Key, Value)>(map.hasher(), map.capacity(), map.len(), output)?;
    map.into_iter().try_for_each(|(key, value)| {
        key.encode(output)?;
        give(value, output)
    })
}

/// Whether a collection made room for `capacity` and has exactly that: room there is no memory
/// for is malformed, not a reason to abort, and so is a room no table has.
fn made_room(
    reserved: Result<(), TryReserveError>,
    made: impl FnOnce() -> usize,
    capacity: usize,
) -> Result<(), Malformed> {
    reserved.map_err(|_| Malformed::Capacity)?;
    if made() == capacity {
        Ok(())
    } else {
        Err(Malformed::Capacity)
    }
}

impl<Key: Encode, Value: Encode> Encode for HashMap<Key, Value, RandomState> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_room::<(Key, Value)>(self.hasher(), self.capacity(), self.len(), output)?;
        self.iter().try_for_each(|(key, value)| {
            key.encode(output)?;
            value.encode(output)
        })
    }
}

impl<Key: Decode + Eq + Hash, Value: Decode> Decode for HashMap<Key, Value, RandomState> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_hash_map(input, Value::decode)
    }
}

/// A map's keys are hashed by the standard library alone, so only its values move.
impl<Key: Encode, Value: Give> Give for HashMap<Key, Value, RandomState> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_hash_map(self, output, Value::give)
    }
}

impl<Key: Forget, Value: Forget> Forget for HashMap<Key, Value, RandomState> {
    fn forget(self) {
        self.into_iter().for_each(|(key, value)| {
            key.forget();
            value.forget();
        });
    }
}

impl<Element: Encode> Encode for HashSet<Element, RandomState> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_room::<(Element, ())>(self.hasher(), self.capacity(), self.len(), output)?;
        self.iter().try_for_each(|element| element.encode(output))
    }
}

impl<Element: Decode + Eq + Hash> Decode for HashSet<Element, RandomState> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let (state, capacity, length) = decode_room(input)?;
        let mut set = HashSet::with_hasher(state);
        made_room(set.try_reserve(capacity), || set.capacity(), capacity)?;
        for _ in 0..length {
            if !set.insert(Element::decode(input)?) {
                return Err(Malformed::Repeated);
            }
        }
        Ok(set)
    }
}

impl<Element: Encode> Give for HashSet<Element, RandomState> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.encode(output)
    }
}

impl<Element: Forget> Forget for HashSet<Element, RandomState> {
    fn forget(self) {
        self.into_iter().for_each(Forget::forget);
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
