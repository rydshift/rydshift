//! `BTreeMap`, `BTreeSet` and `BinaryHeap`: each is made with how its elements compare, and
//! each method is the runtime's. A tree is made with the drops of what it holds, which its
//! methods drop it by; a heap's method that drops its values is handed their drop. A tree's
//! `range` is searched between the ends of a range (`range.rs`).

mod extracted;
mod functions;
mod ordered;
pub(crate) mod range;

use range::RangeCall;

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::collections::collection_parts;
use super::hash_maps::Hashed;
use super::map_halves::Half;
use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

/// Which of the three a call is of.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ordered {
    Map,
    Set,
    Heap,
}

impl Ordered {
    /// What the collection is made with: its keys' `Ord`, or a heap's elements' `PartialOrd`.
    fn comparing(self) -> StdTrait {
        match self {
            Ordered::Map | Ordered::Set => StdTrait::Ord,
            Ordered::Heap => StdTrait::PartialOrd,
        }
    }

    /// What a tree holds, which it is made with the drops of: a map's keys and values, or a set's
    /// elements. A heap is made with none.
    fn held(self) -> Option<Hashed> {
        match self {
            Ordered::Map => Some(Hashed::Map),
            Ordered::Set => Some(Hashed::Set),
            Ordered::Heap => None,
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The witness of `trait_id` that `call` is handed.
    fn handed(&self, call: &Call, trait_id: StdTrait, span: SpanId) -> Option<SwiftExpression> {
        let witness = self
            .handed_witnesses(&call.proofs, &[trait_id], span)?
            .into_iter()
            .next()?;
        Some(SwiftExpression::Metatype(witness))
    }

    pub(super) fn ordered_method(
        &mut self,
        method: CollectionCall,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let operation = method.operation;
        let ordered = Ordered::of(method.kind, self, span)?;
        // The driver names only a method a tree or a heap has.
        let unsupported = |lowering: &Self| {
            lowering.module.error(
                span,
                format!(
                    "rydshift: `{operation:?}`, which no tree or heap has, reached their methods"
                ),
            );
            None
        };
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        if operation == CollectionOperation::New {
            let mut handed = vec![self.handed(call, ordered.comparing(), span)?];
            // A heap grows as its vector does, by the layout of its elements.
            if ordered == Ordered::Heap {
                handed.push(self.vec_growth(call.layouts, span)?);
            }
            if let Some(held) = ordered.held() {
                handed.extend(
                    self.entry_glue(held, collection_parts(output), span)?
                        .drops(),
                );
            }
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member("new")
                    .call(handed),
            );
        }
        if operation == CollectionOperation::WithCapacity && ordered == Ordered::Heap {
            let mut handed = values;
            handed.push(self.handed(call, ordered.comparing(), span)?);
            handed.push(self.vec_growth(call.layouts, span)?);
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member("withCapacity")
                    .call(handed)
                    .tried(),
            );
        }
        let parts = if let Some(Type::Std(_, parts)) = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            parts.as_slice()
        } else {
            &[]
        };
        let objects = ordered == Ordered::Map && parts.get(1).is_some_and(changed_in_place);
        if operation == CollectionOperation::Range && ordered != Ordered::Heap {
            return self.tree_range(
                "range",
                values,
                RangeCall {
                    call,
                    arguments,
                    output,
                    placed: Vec::new(),
                },
                span,
                out,
            );
        }
        // A `&mut` of a value that is an object is the object.
        if operation == CollectionOperation::RangeMut && ordered == Ordered::Map {
            let method = if objects { "range" } else { "rangeMut" };
            return self.tree_range(
                method,
                values,
                RangeCall {
                    call,
                    arguments,
                    output,
                    placed: Vec::new(),
                },
                span,
                out,
            );
        }
        // A `&mut` of a value that is an object is the object.
        if operation == CollectionOperation::ExtractIf && ordered != Ordered::Heap {
            let method = if objects {
                "extractIfValue"
            } else {
                "extractIf"
            };
            return self.tree_extract_if(method, values, call, arguments, span, out);
        }
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a method of a collection without the collection",
            );
            return None;
        };
        // The drop of a heap's values, where they have glue, which the method is handed last.
        let element_drop = |lowering: &Self| -> Option<Vec<SwiftExpression>> {
            match parts.first() {
                Some(element) => Some(lowering.glue_drop(element, span)?.into_iter().collect()),
                None => Some(Vec::new()),
            }
        };
        let called =
            |name: &str, handed: Vec<SwiftExpression>| receiver.clone().member(name).call(handed);
        let keyed = |lowering: &Self, value: Option<SwiftExpression>| {
            lowering.key_argument(value, arguments, parts, span)
        };
        let borrowed = |lowering: &Self, value: Option<SwiftExpression>| {
            let Some(value) = value else {
                lowering
                    .module
                    .error(span, "rydshift: a borrowed tree query without its key");
                return None;
            };
            let mut handed = vec![value];
            handed.extend(
                lowering
                    .handed_witnesses(
                        &call.proofs,
                        &[StdTrait::View(ViewTrait::Borrow), StdTrait::Ord],
                        span,
                    )?
                    .into_iter()
                    .map(SwiftExpression::Metatype),
            );
            Some(handed)
        };
        let made = match (ordered, operation) {
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Len) => {
                receiver.member("len")
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::IsEmpty) => {
                receiver.member("isEmpty")
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::Clear) => {
                called("clear", Vec::new()).tried()
            }
            (Ordered::Heap, CollectionOperation::Clear) => {
                called("clear", element_drop(self)?).tried()
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Iter) => {
                called("iter", Vec::new())
            }
            (Ordered::Map, CollectionOperation::Keys) => called("keys", Vec::new()),
            (Ordered::Map, CollectionOperation::Values) => called("values", Vec::new()),
            (Ordered::Map, CollectionOperation::IntoKeys | CollectionOperation::IntoValues) => {
                let half = Half::of(operation == CollectionOperation::IntoKeys);
                let map = arguments.first().map(|map| &map.ty)?;
                self.map_half(receiver.clone(), map, CollectionKind::BTreeMap, half, span)?
            }
            (Ordered::Map, CollectionOperation::ValuesMut) => {
                called(if objects { "values" } else { "valuesMut" }, Vec::new())
            }
            (Ordered::Map, CollectionOperation::IterMut) => {
                called(if objects { "iter" } else { "iterMut" }, Vec::new())
            }
            (Ordered::Map, CollectionOperation::Insert)
            | (Ordered::Set, CollectionOperation::Insert) => {
                let mut handed = vec![keyed(self, values.next())?];
                handed.extend(values);
                called("insert", handed).tried()
            }
            (Ordered::Map, CollectionOperation::Get) | (Ordered::Set, CollectionOperation::Get) => {
                called("getBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map, CollectionOperation::GetKeyValue) => {
                called("getKeyValueBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map, CollectionOperation::GetMut) => called(
                if objects {
                    "getBorrowed"
                } else {
                    "getMutBorrowed"
                },
                borrowed(self, values.next())?,
            )
            .tried(),
            (Ordered::Map, CollectionOperation::ContainsKey) => {
                called("containsKeyBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Set, CollectionOperation::Contains) => {
                called("containsBorrowed", borrowed(self, values.next())?).tried()
            }
            // The value made is compared with the one sought by `==`.
            (Ordered::Set, CollectionOperation::GetOrInsertWith) => {
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.extend(
                    self.handed_witnesses(&call.proofs, &[StdTrait::PartialEq], span)?
                        .into_iter()
                        .map(SwiftExpression::Metatype),
                );
                called("getOrInsertWith", handed).tried()
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::Remove) => {
                called("removeBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map, CollectionOperation::RemoveEntry) => {
                called("removeEntryBorrowed", borrowed(self, values.next())?).tried()
            }
            (Ordered::Map, CollectionOperation::Entry) => called("entry", values.collect()).tried(),
            (Ordered::Map, CollectionOperation::Retain) => called(
                if objects { "retainObjects" } else { "retain" },
                values.collect(),
            )
            .tried(),
            (Ordered::Set, CollectionOperation::Retain) => {
                called("retain", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::Retain) => {
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.extend(element_drop(self)?);
                called("retain", handed).tried()
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Extend) => {
                let Some(value) = values.next() else {
                    self.module
                        .error(span, "rydshift: an `extend` without what it extends by");
                    return None;
                };
                let iterator = self.extended_iterator(value, call, arguments, span)?;
                called("extend", vec![iterator]).tried()
            }
            (Ordered::Map, CollectionOperation::FirstKeyValue) => {
                called("firstKeyValue", Vec::new())
            }
            (Ordered::Map, CollectionOperation::LastKeyValue) => called("lastKeyValue", Vec::new()),
            (Ordered::Set, CollectionOperation::First) => called("first", Vec::new()),
            (Ordered::Set, CollectionOperation::Last) => called("last", Vec::new()),
            (Ordered::Map | Ordered::Set, CollectionOperation::PopFirst) => {
                called("popFirst", Vec::new())
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::PopLast) => {
                called("popLast", Vec::new())
            }
            (Ordered::Map | Ordered::Set, CollectionOperation::SplitOff) => {
                called("splitOff", vec![keyed(self, values.next())?]).tried()
            }
            (Ordered::Map | Ordered::Set | Ordered::Heap, CollectionOperation::Append) => {
                called("append", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::Union) => called("union", values.collect()),
            (Ordered::Set, CollectionOperation::SymmetricDifference) => {
                called("symmetricDifference", values.collect())
            }
            (Ordered::Set, CollectionOperation::Intersection) => {
                called("intersection", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::Difference) => {
                called("difference", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::IsSubset) => {
                called("isSubset", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::IsSuperset) => {
                called("isSuperset", values.collect()).tried()
            }
            (Ordered::Set, CollectionOperation::IsDisjoint) => {
                called("isDisjoint", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::Push) => called("push", values.collect()).tried(),
            (Ordered::Heap, CollectionOperation::Pop) => called("pop", element_drop(self)?).tried(),
            (Ordered::Heap, CollectionOperation::Peek) => called("peek", Vec::new()),
            (Ordered::Heap, CollectionOperation::PeekMut) => called("peekMut", Vec::new()),
            (Ordered::Heap, CollectionOperation::Drain) => match parts.first() {
                Some(element) => {
                    self.module
                        .items_dropped(called("drain", Vec::new()), element, span)?
                }
                None => called("drain", Vec::new()),
            },
            (Ordered::Heap, CollectionOperation::IntoSortedVec) => {
                called("intoSortedVec", element_drop(self)?).tried()
            }
            (Ordered::Heap, CollectionOperation::IntoVec) => called("intoVec", Vec::new()),
            (Ordered::Heap, CollectionOperation::Capacity) => receiver.member("capacity"),
            (Ordered::Heap, CollectionOperation::Reserve) => {
                called("reserve", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::ReserveExact) => {
                called("reserveExact", values.collect()).tried()
            }
            (Ordered::Heap, CollectionOperation::TryReserve) => {
                called("tryReserve", values.collect())
            }
            (Ordered::Heap, CollectionOperation::TryReserveExact) => {
                called("tryReserveExact", values.collect())
            }
            (Ordered::Heap, CollectionOperation::ShrinkTo) => called("shrinkTo", values.collect()),
            (Ordered::Heap, CollectionOperation::ShrinkToFit) => called("shrinkToFit", Vec::new()),
            (
                Ordered::Map | Ordered::Set | Ordered::Heap,
                CollectionOperation::New
                | CollectionOperation::WithCapacity
                | CollectionOperation::WithHasher
                | CollectionOperation::WithCapacityAndHasher
                | CollectionOperation::Capacity
                | CollectionOperation::Reserve
                | CollectionOperation::ReserveExact
                | CollectionOperation::TryReserve
                | CollectionOperation::TryReserveExact
                | CollectionOperation::ShrinkTo
                | CollectionOperation::ShrinkToFit
                | CollectionOperation::Hasher
                | CollectionOperation::From
                | CollectionOperation::GetDisjointMut
                | CollectionOperation::GetOrInsertWith
                | CollectionOperation::Drain
                | CollectionOperation::Range
                | CollectionOperation::ExtractIf
                | CollectionOperation::Front
                | CollectionOperation::Back
                | CollectionOperation::PushFront
                | CollectionOperation::PushBack
                | CollectionOperation::PopFront
                | CollectionOperation::PopBack
                | CollectionOperation::RotateLeft
                | CollectionOperation::RotateRight
                | CollectionOperation::Truncate
                | CollectionOperation::AsSlices
                | CollectionOperation::AsMutSlices
                | CollectionOperation::Swap
                | CollectionOperation::SwapRemoveFront
                | CollectionOperation::SwapRemoveBack
                | CollectionOperation::FrontMut
                | CollectionOperation::BackMut
                | CollectionOperation::RangeMut
                | CollectionOperation::RetainMut
                | CollectionOperation::Resize
                | CollectionOperation::ResizeWith
                | CollectionOperation::BinarySearch
                | CollectionOperation::BinarySearchBy
                | CollectionOperation::BinarySearchByKey
                | CollectionOperation::PartitionPoint
                | CollectionOperation::PopFrontIf
                | CollectionOperation::PopBackIf
                | CollectionOperation::MakeContiguous
                | CollectionOperation::Insert
                | CollectionOperation::Get
                | CollectionOperation::GetKeyValue
                | CollectionOperation::GetMut
                | CollectionOperation::Remove
                | CollectionOperation::RemoveEntry
                | CollectionOperation::Contains
                | CollectionOperation::ContainsKey
                | CollectionOperation::Keys
                | CollectionOperation::Values
                | CollectionOperation::IntoKeys
                | CollectionOperation::IntoValues
                | CollectionOperation::ValuesMut
                | CollectionOperation::IterMut
                | CollectionOperation::Entry
                | CollectionOperation::Union
                | CollectionOperation::Intersection
                | CollectionOperation::Difference
                | CollectionOperation::SymmetricDifference
                | CollectionOperation::IsSubset
                | CollectionOperation::IsSuperset
                | CollectionOperation::IsDisjoint
                | CollectionOperation::First
                | CollectionOperation::Last
                | CollectionOperation::FirstKeyValue
                | CollectionOperation::LastKeyValue
                | CollectionOperation::PopFirst
                | CollectionOperation::PopLast
                | CollectionOperation::SplitOff
                | CollectionOperation::Push
                | CollectionOperation::Pop
                | CollectionOperation::Peek
                | CollectionOperation::PeekMut
                | CollectionOperation::IntoSortedVec
                | CollectionOperation::IntoVec,
            ) => return unsupported(self),
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }
}
