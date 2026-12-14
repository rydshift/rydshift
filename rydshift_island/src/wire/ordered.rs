//! An ordered map or set: its length as a `u32`, the height of its tree as a byte, how many
//! entries each node of the tree holds, a byte each, a node before its children and those in
//! order, then each key and its value, or each element, in order. Which keys a search compares
//! follows the shape of the tree, so the tree made again of that shape is the same collection,
//! and no key is compared to make it.

use crate::__rydshift_extern_std::collections::{BTreeMap, BTreeSet};
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::vec::Vec;

use super::cells::Walker;
use super::forget::Forget;
use super::parts::take_elements;
use super::{Decode, Encode, Give, Input, Malformed, TooLong, encode_length};

/// The shape of a tree: its height and how many entries each node holds.
struct Tree {
    height: u8,
    nodes: Vec<u8>,
}

impl Tree {
    /// The shape `shape` reads of a tree, which gives its height and hands over each node's count:
    /// no tree memory holds is as high as a byte counts, and no node holds more than eleven.
    fn of(shape: impl FnOnce(&mut dyn FnMut(usize)) -> usize) -> Result<Tree, TooLong> {
        let mut nodes = Vec::new();
        let mut wide = None;
        let height = shape(&mut |count| match u8::try_from(count) {
            Ok(count) => nodes.push(count),
            Err(_) => wide = Some(count),
        });
        match (u8::try_from(height), wide) {
            (Ok(height), None) => Ok(Tree { height, nodes }),
            (Ok(_), Some(count)) => Err(TooLong(count)),
            (Err(_), _) => Err(TooLong(height)),
        }
    }

    /// Writes what comes before the entries of a collection of `length`.
    fn encode(&self, length: usize, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(length, output)?;
        self.height.encode(output)?;
        output.extend_from_slice(&self.nodes);
        Ok(())
    }

    /// What comes before a collection's entries, and how many there are: as many as its nodes
    /// hold.
    fn decode(input: &mut Input<'_>) -> Result<(Tree, usize), Malformed> {
        /// Reads the node of `height` above the leaves and those under it.
        fn node(
            input: &mut Input<'_>,
            height: u8,
            nodes: &mut Vec<u8>,
        ) -> Result<usize, Malformed> {
            let count = u8::decode(input)?;
            nodes.push(count);
            let mut held = usize::from(count);
            if let Some(below) = height.checked_sub(1) {
                if count == 0 {
                    return Err(Malformed::Tree);
                }
                for _ in 0..=count {
                    held = held
                        .checked_add(node(input, below, nodes)?)
                        .ok_or(Malformed::Tree)?;
                }
            }
            Ok(held)
        }
        let length = input.length()?;
        let height = u8::decode(input)?;
        let mut nodes = Vec::new();
        if node(input, height, &mut nodes)? != length {
            return Err(Malformed::Tree);
        }
        Ok((Tree { height, nodes }, length))
    }
}

/// Reads a map as its codec does, each key as `key` reads one and each value as `value` does.
pub fn take_map<Key, Value>(
    input: &mut Input<'_>,
    mut key: impl FnMut(&mut Input<'_>) -> Result<Key, Malformed>,
    mut value: impl FnMut(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<BTreeMap<Key, Value>, Malformed> {
    let (tree, length) = Tree::decode(input)?;
    let entries = take_elements(input, length, |input| Ok((key(input)?, value(input)?)))?;
    BTreeMap::rydshift_shaped(
        usize::from(tree.height),
        &mut tree.nodes.into_iter().map(usize::from),
        &mut entries.into_iter(),
    )
    .ok_or(Malformed::Tree)
}

/// Reads a set as its codec does, each element as `element` reads one.
pub fn take_set<Element>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<BTreeSet<Element>, Malformed> {
    let (tree, length) = Tree::decode(input)?;
    let elements = take_elements(input, length, element)?;
    BTreeSet::rydshift_shaped(
        usize::from(tree.height),
        &mut tree.nodes.into_iter().map(usize::from),
        &mut elements.into_iter(),
    )
    .ok_or(Malformed::Tree)
}

/// Writes `map`, given back, each key moved into what `key` writes of it and each value into
/// what `value` does.
pub fn give_map<Key, Value>(
    map: BTreeMap<Key, Value>,
    output: &mut Vec<u8>,
    mut key: impl FnMut(Key, &mut Vec<u8>) -> Result<(), TooLong>,
    mut value: impl FnMut(Value, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    Tree::of(|counted| map.rydshift_shape(counted))?.encode(map.len(), output)?;
    map.into_iter().try_for_each(|(held, paired)| {
        key(held, output)?;
        value(paired, output)
    })
}

/// Writes `set`, given back, each element moved into what `element` writes of it.
pub fn give_set<Element>(
    set: BTreeSet<Element>,
    output: &mut Vec<u8>,
    mut element: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    Tree::of(|counted| set.rydshift_shape(counted))?.encode(set.len(), output)?;
    set.into_iter().try_for_each(|held| element(held, output))
}

impl<Key: Encode, Value: Encode> Encode for BTreeMap<Key, Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        Tree::of(|counted| self.rydshift_shape(counted))?.encode(self.len(), output)?;
        self.iter().try_for_each(|(key, value)| {
            key.encode(output)?;
            value.encode(output)
        })
    }
}

impl<Key: Decode, Value: Decode> Decode for BTreeMap<Key, Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_map(input, Key::decode, Value::decode)
    }
}

impl<Key: Give, Value: Give> Give for BTreeMap<Key, Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_map(self, output, Key::give, Value::give)
    }
}

impl<Key: Forget, Value: Forget> Forget for BTreeMap<Key, Value> {
    fn forget(self) {
        self.into_iter().for_each(|(key, value)| {
            key.forget();
            value.forget();
        });
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|(key, value)| {
            walker.visit(key);
            walker.visit(value);
        });
    }
}

impl<Element: Encode> Encode for BTreeSet<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        Tree::of(|counted| self.rydshift_shape(counted))?.encode(self.len(), output)?;
        self.iter().try_for_each(|element| element.encode(output))
    }
}

impl<Element: Decode> Decode for BTreeSet<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_set(input, Element::decode)
    }
}

impl<Element: Give> Give for BTreeSet<Element> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give_set(self, output, Element::give)
    }
}

impl<Element: Forget> Forget for BTreeSet<Element> {
    fn forget(self) {
        self.into_iter().for_each(Forget::forget);
    }

    fn walk(&self, walker: &mut Walker) {
        self.iter().for_each(|element| walker.visit(element));
    }
}
