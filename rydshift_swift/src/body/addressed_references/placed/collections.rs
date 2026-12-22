//! The getters of the standard library's collections where the crate reads the addresses of
//! references to what they give: each placed where the driver lays out the collection's entries
//! or nodes.

use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::Lowering;
use super::{bytes, element_row};
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

/// Which parts of a collection's entries a getter gives references to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Given {
    Keys,
    Values,
    Entries,
}

/// The layout of a collection of `kind`, as the runtime takes it.
pub(in crate::body::addressed_references) fn collection_row(
    kind: CollectionKind,
    layout: ElementLayout,
) -> Option<SwiftExpression> {
    match (kind, layout) {
        (CollectionKind::VecDeque | CollectionKind::BinaryHeap, ElementLayout::Row { .. }) => {
            element_row(layout)
        }
        // A list's element lies in its node, which is an object of its own.
        (CollectionKind::LinkedList, ElementLayout::Payloads { first, .. }) => Some(bytes(first)),
        (
            CollectionKind::HashMap | CollectionKind::HashSet,
            ElementLayout::Entries {
                size,
                align,
                key,
                value,
            },
        ) => Some(Runtime::EntryRow.value().call(vec![
            bytes(size),
            bytes(align),
            bytes(key),
            bytes(value),
        ])),
        (
            CollectionKind::BTreeMap | CollectionKind::BTreeSet,
            ElementLayout::Nodes {
                node,
                key,
                value,
                keys,
                values,
            },
        ) => Some(
            Runtime::NodeRow.value().call_with(
                [
                    ("node", node),
                    ("key", key),
                    ("value", value),
                    ("keys", keys),
                    ("values", values),
                ]
                .into_iter()
                .map(|(label, value)| Argument {
                    label: Some(label.to_owned()),
                    value: bytes(value),
                })
                .collect(),
            ),
        ),
        (
            CollectionKind::HashMap
            | CollectionKind::HashSet
            | CollectionKind::VecDeque
            | CollectionKind::BTreeMap
            | CollectionKind::BTreeSet
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList,
            ElementLayout::Row { .. }
            | ElementLayout::Entries { .. }
            | ElementLayout::Nodes { .. }
            | ElementLayout::Payloads { .. },
        ) => None,
    }
}

/// What the getter `operation` of a collection of `kind` gives references to, where it lends
/// them. None for anything else.
fn given_parts(kind: CollectionKind, operation: CollectionOperation) -> Option<Given> {
    let given = match operation {
        CollectionOperation::Get
        | CollectionOperation::GetMut
        | CollectionOperation::Values
        | CollectionOperation::ValuesMut
        | CollectionOperation::First
        | CollectionOperation::Last
        | CollectionOperation::Front
        | CollectionOperation::FrontMut
        | CollectionOperation::Back
        | CollectionOperation::BackMut
        | CollectionOperation::Peek
        | CollectionOperation::PeekMut => Given::Values,
        CollectionOperation::Keys => Given::Keys,
        CollectionOperation::Iter
        | CollectionOperation::IterMut
        | CollectionOperation::FirstKeyValue
        | CollectionOperation::LastKeyValue => Given::Entries,
        _ => return None,
    };
    // What a set or a sequence holds is in its keys' place, which each of its getters gives.
    Some(
        if matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap) {
            given
        } else {
            Given::Keys
        },
    )
}

/// The member of the placed getter `operation` of a collection of `kind`.
fn placed_member(kind: CollectionKind, operation: CollectionOperation) -> Option<&'static str> {
    let map = matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap);
    Some(match (kind, operation) {
        (CollectionKind::BinaryHeap, CollectionOperation::Peek) => "peekPlaced",
        (CollectionKind::BinaryHeap, CollectionOperation::PeekMut) => "peekMutPlaced",
        (_, CollectionOperation::Get | CollectionOperation::GetMut) => "getPlaced",
        (_, CollectionOperation::Iter | CollectionOperation::IterMut) => "iterPlaced",
        (_, CollectionOperation::Keys) if map => "keysPlaced",
        (_, CollectionOperation::Values | CollectionOperation::ValuesMut) if map => "valuesPlaced",
        (CollectionKind::BTreeMap, CollectionOperation::FirstKeyValue) => "firstKeyValuePlaced",
        (CollectionKind::BTreeMap, CollectionOperation::LastKeyValue) => "lastKeyValuePlaced",
        (CollectionKind::BTreeSet, CollectionOperation::First) => "firstPlaced",
        (CollectionKind::BTreeSet, CollectionOperation::Last) => "lastPlaced",
        (
            CollectionKind::VecDeque | CollectionKind::LinkedList,
            CollectionOperation::Front | CollectionOperation::FrontMut,
        ) => "frontPlaced",
        (
            CollectionKind::VecDeque | CollectionKind::LinkedList,
            CollectionOperation::Back | CollectionOperation::BackMut,
        ) => "backPlaced",
        _ => return None,
    })
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn placed_collection_getter(
        &mut self,
        method: CollectionCall,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let CollectionCall { kind, operation } = method;
        let given = given_parts(kind, operation)?;
        let receiver = arguments.first()?;
        let Type::Std(_, parts) = receiver.ty.peel_references() else {
            return None;
        };
        let (key, value) = match kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => (parts.first(), parts.get(1)),
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => (parts.first(), None),
        };
        let held = |part: Option<&Type>| part.is_some_and(|part| self.held_part(part));
        let (key_held, value_held) = (held(key), held(value));
        let places = match given {
            Given::Keys => key_held,
            Given::Values => value_held,
            Given::Entries => key_held || value_held,
        };
        if !places {
            return None;
        }
        let layout = self.body.element_layout(span);
        let (Some(member), Some(row)) = (
            placed_member(kind, operation),
            layout.and_then(|layout| collection_row(kind, layout)),
        ) else {
            // What gives references to them in no row the driver lays out has no place.
            for part in [key, value].into_iter().flatten() {
                if self.held_part(part) {
                    self.unplaced(part, span);
                }
            }
            return None;
        };
        let collection = self.value(receiver, out)?;
        let mut handed = Vec::new();
        let gets = matches!(
            operation,
            CollectionOperation::Get | CollectionOperation::GetMut
        );
        if gets {
            handed.push(self.value(arguments.get(1)?, out)?);
            let witnesses = match kind {
                CollectionKind::HashMap | CollectionKind::HashSet => vec![
                    StdTrait::View(ViewTrait::Borrow),
                    StdTrait::Hash,
                    StdTrait::PartialEq,
                    StdTrait::BuildHasher,
                ],
                CollectionKind::BTreeMap | CollectionKind::BTreeSet => {
                    vec![StdTrait::View(ViewTrait::Borrow), StdTrait::Ord]
                }
                CollectionKind::VecDeque
                | CollectionKind::BinaryHeap
                | CollectionKind::LinkedList => Vec::new(),
            };
            handed.extend(
                self.handed_witnesses(&call.proofs, &witnesses, span)?
                    .into_iter()
                    .map(SwiftExpression::Metatype),
            );
        }
        handed.push(row);
        // An entry's key and value are each the `MutRef` of its place or the value, as its type
        // holds it.
        if given == Given::Entries
            && matches!(kind, CollectionKind::HashMap | CollectionKind::BTreeMap)
        {
            let part = |kept: bool| {
                Runtime::RawPointers
                    .value()
                    .member(if kept { "keptPart" } else { "valuePart" })
            };
            handed.push(part(key_held));
            // A `&mut` of a value held by value is the place, whether or not the crate reads it.
            handed.push(part(
                value_held
                    || operation == CollectionOperation::IterMut
                        && !value.is_some_and(mutable_reference_is_object),
            ));
        }
        let borrowed = gets && kind != CollectionKind::VecDeque;
        let member = if borrowed {
            "getPlacedBorrowed"
        } else {
            member
        };
        let made = collection.member(member).call(handed);
        Some(Some(if borrowed { made.tried() } else { made }))
    }
}
