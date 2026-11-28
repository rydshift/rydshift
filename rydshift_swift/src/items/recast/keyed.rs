//! The runtime's maps and sets crossing a call: each made again around its keys and values
//! recast.

use super::{Crossing, Leaf, Remade, each, runtime_arguments};
use crate::runtime::Runtime;
use crate::swift::{Expression, Type as SwiftType};

/// The runtime's maps and sets, made again around their keys and values.
const KEYED: [Runtime; 4] = [
    Runtime::HashMap,
    Runtime::BTreeMap,
    Runtime::HashSet,
    Runtime::BTreeSet,
];

/// `value`, a map or a set of the runtime's of `from`, as `to`, where it is one: made again around
/// each key and value made the other's, each key made back where it hashes or compares, or in a
/// place, a view of the other's (`HashMapPlaced.swift`, `BTreeMapPlaced.swift`). None where it is
/// no map or set; a failure inside is `Some(None)`.
pub(super) fn recast_keyed(
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
) -> Option<Option<Expression>> {
    let (runtime, froms, tos) = KEYED.into_iter().find_map(|runtime| {
        Some((
            runtime,
            runtime_arguments(from, runtime)?,
            runtime_arguments(to, runtime)?,
        ))
    })?;
    Some(recast_keyed_parts(
        value,
        runtime,
        (froms, tos),
        leaf,
        remade,
        crossing,
    ))
}

/// `value`, a map or a set of `runtime` whose type arguments are `froms`, as one of `tos`.
fn recast_keyed_parts(
    value: Expression,
    runtime: Runtime,
    (froms, tos): (&[SwiftType], &[SwiftType]),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
) -> Option<Expression> {
    let (from_key, to_key) = (froms.first()?, tos.first()?);
    let held = if matches!(runtime, Runtime::HashMap | Runtime::BTreeMap) {
        Some((froms.get(1)?, tos.get(1)?))
    } else {
        None
    };
    let keys = |crossing| -> Option<[Expression; 2]> {
        Some([
            each(from_key, to_key, leaf, remade, crossing)?,
            each(to_key, from_key, leaf, remade, Crossing::Moved)?,
        ])
    };
    match (crossing, held) {
        // A set is a view of the other's map of its values to nothing.
        (Crossing::Placed, None) => {
            Some(value.member("placed").call(keys(Crossing::Moved)?.to_vec()))
        }
        (Crossing::Placed, Some((from_value, to_value))) => {
            let mut crossings = Vec::new();
            if from_key != to_key {
                crossings.extend(keys(Crossing::Moved)?);
            }
            crossings.push(each(from_value, to_value, leaf, remade, Crossing::Placed)?);
            crossings.push(each(to_value, from_value, leaf, remade, Crossing::Moved)?);
            Some(value.member("placed").call(crossings))
        }
        (Crossing::Moved, None) => Some(
            value
                .member("crossed")
                .call(keys(Crossing::Moved)?.to_vec()),
        ),
        (Crossing::Moved, Some((from_value, to_value))) => {
            let keyed = if from_key == to_key {
                value
            } else {
                value
                    .member("crossedKeys")
                    .call(keys(Crossing::Moved)?.to_vec())
            };
            if from_value == to_value {
                return Some(keyed);
            }
            let there = each(from_value, to_value, leaf, remade, Crossing::Moved)?;
            // A tree drops what it holds made back.
            Some(if runtime == Runtime::BTreeMap {
                let back = each(to_value, from_value, leaf, remade, Crossing::Moved)?;
                keyed.member("crossed").call(vec![there, back])
            } else {
                keyed.member("crossed").call(vec![there])
            })
        }
    }
}
