//! The getters of the standard library's collections where the crate reads the addresses of
//! references to what they give: each placed where the driver lays out the collection's entries
//! or nodes.

use rydshift_ir::body::ElementLayout;
use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::Lowering;
use super::element_row;
use crate::calls::indexing::IndexSite;
use crate::calls::indexing::collections::Looked;
use crate::calls::trees::range::RangeCall;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;
use rydshift_ir::located::handed_location;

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
    layout: ElementLayout<SwiftExpression>,
) -> Option<SwiftExpression> {
    match (kind, layout) {
        (
            CollectionKind::VecDeque | CollectionKind::BinaryHeap,
            row @ ElementLayout::Row { .. },
        ) => element_row(row),
        // A list's element lies in its node, which is an object of its own.
        (CollectionKind::LinkedList, ElementLayout::Payloads { first, .. }) => Some(first),
        (
            CollectionKind::HashMap | CollectionKind::HashSet,
            ElementLayout::Entries {
                size,
                align,
                key,
                value,
            },
        ) => Some(
            Runtime::EntryRow
                .value()
                .call(vec![size, align, key, value]),
        ),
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
                    value,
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
        | CollectionOperation::PeekMut
        | CollectionOperation::GetDisjointMut => Given::Values,
        CollectionOperation::Keys
        | CollectionOperation::Union
        | CollectionOperation::Intersection
        | CollectionOperation::Difference
        | CollectionOperation::SymmetricDifference => Given::Keys,
        CollectionOperation::Iter
        | CollectionOperation::IterMut
        | CollectionOperation::GetKeyValue
        | CollectionOperation::FirstKeyValue
        | CollectionOperation::LastKeyValue
        | CollectionOperation::Range
        | CollectionOperation::RangeMut => Given::Entries,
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
        (_, CollectionOperation::GetKeyValue) => "getKeyValuePlacedBorrowed",
        (_, CollectionOperation::Iter | CollectionOperation::IterMut) => "iterPlaced",
        (_, CollectionOperation::Range | CollectionOperation::RangeMut) => "rangePlaced",
        (_, CollectionOperation::GetDisjointMut) => "getDisjointPlaced",
        (_, CollectionOperation::Union) => "union",
        (_, CollectionOperation::Intersection) => "intersection",
        (_, CollectionOperation::Difference) => "difference",
        (_, CollectionOperation::SymmetricDifference) => "symmetricDifference",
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

/// A placed getter of a collection: its member, how the collection's elements lie, and how each
/// part of an entry is given.
struct Placing {
    member: &'static str,
    row: SwiftExpression,
    entries: Vec<SwiftExpression>,
}

impl<'ir> Lowering<'ir, '_> {
    /// How the getter `method` of `receiver`, a borrowed collection, at `span` gives what it lends
    /// where that lies, where the crate reads that. `None` where it reads none of it.
    fn collection_placing(
        &mut self,
        method: CollectionCall,
        receiver: &Type,
        span: SpanId,
    ) -> Option<Placing> {
        let CollectionCall { kind, operation } = method;
        let given = given_parts(kind, operation)?;
        let Type::Std(_, parts) = receiver.peel_references() else {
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
        let layout = self.layout_at(span);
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
        let mut entries = Vec::new();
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
            entries.push(part(key_held));
            // A `&mut` of a value held by value is the place, whether or not the crate reads it.
            entries.push(part(
                value_held
                    || matches!(
                        operation,
                        CollectionOperation::IterMut | CollectionOperation::RangeMut
                    ) && !value.is_some_and(mutable_reference_is_object),
            ));
        }
        Some(Placing {
            member,
            row,
            entries,
        })
    }

    /// `Index::index(base, index)` of a deque or a map, the call `call` at `span`: the `MutRef` of
    /// where what it gives lies. `None` where the crate reads the address of none.
    pub(super) fn placed_collection_index(
        &mut self,
        call: &'ir Call,
        [base, index]: [&'ir Expression; 2],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let kind = CollectionKind::of(&base.ty)?;
        let Type::Std(_, parts) = base.ty.peel_references() else {
            return None;
        };
        let given = match kind {
            CollectionKind::HashMap | CollectionKind::BTreeMap => parts.get(1),
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => parts.first(),
        };
        if !given.is_some_and(|given| self.held_part(given)) {
            return None;
        }
        let layout = self.layout_at(span)?;
        let row = collection_row(kind, layout)?;
        let caller = handed_location(call);
        let location = match caller {
            Some(caller) => Some(self.caller_location(caller, span)?),
            None => None,
        };
        let looked = Looked {
            location,
            proof: call.proofs.iter().find(|proof| {
                matches!(
                    proof.trait_ref.trait_id,
                    TraitId::Std(StdTrait::Index | StdTrait::IndexMut)
                )
            }),
            row: Some(row),
        };
        let site = IndexSite {
            base,
            index,
            caller,
        };
        Some(self.collection_index(kind, site, looked, span, out))
    }

    /// The iterator of `iterable`, a collection the `for` loop at `looped` borrows, which lends
    /// each item where it lies. `None` where the crate reads the address of none of them.
    pub(in crate::body) fn placed_items(
        &mut self,
        iterable: &'ir Expression,
        looped: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Type::Reference { mutable, pointee } = &iterable.ty else {
            return None;
        };
        let operation = if *mutable {
            CollectionOperation::IterMut
        } else {
            CollectionOperation::Iter
        };
        let method = CollectionCall {
            kind: CollectionKind::of(pointee)?,
            operation,
        };
        let placing = self.collection_placing(method, pointee, looped)?;
        Some(self.value(iterable, out).map(|collection| {
            collection.member(placing.member).call(
                std::iter::once(placing.row)
                    .chain(placing.entries)
                    .collect(),
            )
        }))
    }

    /// `keys`, of type `ty`, what a getter looks up: an array of references that keep where they
    /// lie as one of what each refers to, which the getter hashes and compares.
    pub(crate) fn read_keys(
        &self,
        keys: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Type::Array { element, .. } = ty else {
            return Some(keys);
        };
        let Type::Reference { pointee, .. } = element.as_ref() else {
            return Some(keys);
        };
        if !self.module.held_reference(element) {
            return Some(keys);
        }
        let key = "key".to_owned();
        Some(keys.member("map").call(vec![SwiftExpression::Closure {
            params: vec![(key.clone(), self.module.swift_type(element, Some(span))?)],
            throws: None,
            output: self.module.swift_type(pointee, Some(span))?,
            body: vec![Statement::Return(Some(
                SwiftExpression::Name(key).member("value"),
            ))],
        }]))
    }

    pub(super) fn placed_collection_getter(
        &mut self,
        method: CollectionCall,
        (call, output): (&'ir Call, &'ir Type),
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let CollectionCall { kind, operation } = method;
        let receiver = arguments.first()?;
        // The pieces of a deque's ring, kept where they lie, are its windows.
        if operation == CollectionOperation::AsSlices
            && let Type::Tuple(slices) = output
            && slices
                .first()
                .is_some_and(|slice| self.module.addressed_reference(slice))
        {
            let deque = self.value(receiver, out);
            return Some(deque.map(|deque| deque.member("asMutSlices").call(Vec::new())));
        }
        let Placing {
            member,
            row,
            entries,
        } = self.collection_placing(method, &receiver.ty, span)?;
        // An operation on two sets walks sets of the places of the elements of both.
        if matches!(
            operation,
            CollectionOperation::Union
                | CollectionOperation::Intersection
                | CollectionOperation::Difference
                | CollectionOperation::SymmetricDifference
        ) {
            let mut sets = self
                .operands(arguments.iter(), out)?
                .into_iter()
                .map(|set| set.member("elementsPlaced").call(vec![row.clone()]));
            let first = sets.next()?;
            let made = first.member(member).call(sets.collect());
            // A tree's difference and intersection compare the sets' ends as they are made.
            let compares = kind == CollectionKind::BTreeSet
                && matches!(
                    operation,
                    CollectionOperation::Intersection | CollectionOperation::Difference
                );
            return Some(Some(if compares { made.tried() } else { made }));
        }
        if matches!(
            operation,
            CollectionOperation::Range | CollectionOperation::RangeMut
        ) {
            let values = self.operands(arguments.iter(), out)?;
            if kind != CollectionKind::VecDeque {
                let placed = std::iter::once(row).chain(entries).collect();
                let range = RangeCall {
                    call,
                    arguments,
                    output,
                    placed,
                };
                return Some(self.tree_range(member, values, range, span, out));
            }
            let mut values = values.into_iter();
            let deque = values.next()?;
            return Some(Some(
                deque
                    .member(member)
                    .call(values.chain(std::iter::once(row)).collect())
                    .tried(),
            ));
        }
        let gets_one = matches!(
            operation,
            CollectionOperation::Get | CollectionOperation::GetMut
        );
        let gets = gets_one
            || matches!(
                operation,
                CollectionOperation::GetKeyValue | CollectionOperation::GetDisjointMut
            );
        let collection = self.value(receiver, out)?;
        let mut handed = Vec::new();
        if gets {
            let looked = arguments.get(1)?;
            let keys = self.value(looked, out)?;
            handed.push(self.read_keys(keys, &looked.ty, span)?);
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
        handed.extend(entries);
        let borrowed = gets && kind != CollectionKind::VecDeque;
        let member = if borrowed && gets_one {
            "getPlacedBorrowed"
        } else {
            member
        };
        let made = collection.member(member).call(handed);
        Some(Some(if borrowed { made.tried() } else { made }))
    }
}
