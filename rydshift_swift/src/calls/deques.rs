//! `VecDeque`: each method the runtime's, including its contiguous mutable view. One that drops
//! elements is handed their drop, where they have glue.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::ranges::slice_bounds;
use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

/// The type of what the deque `receiver` is of holds.
fn element_of(receiver: Option<&Expression>) -> Option<&Type> {
    if let Some(Type::Std(StdType::VecDeque, parts)) =
        receiver.map(|deque| deque.ty.peel_references())
    {
        parts.first()
    } else {
        None
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn deque_method(
        &mut self,
        operation: CollectionOperation,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        // A deque made empty or with room grows by the layout of its elements.
        if operation == CollectionOperation::New {
            let growth = self.vec_growth(call.layouts, span)?;
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?).call_labelled("growth", growth),
            );
        }
        if operation == CollectionOperation::WithCapacity {
            let mut handed = values;
            handed.push(self.vec_growth(call.layouts, span)?);
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member("withCapacity")
                    .call(handed)
                    .tried(),
            );
        }
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a method of a collection without the collection",
            );
            return None;
        };
        let element = element_of(arguments.first());
        // A `&mut` of an element that is an object is the object.
        let objects = element.is_some_and(changed_in_place);
        let called =
            |name: &str, handed: Vec<SwiftExpression>| receiver.clone().member(name).call(handed);
        // What a method that drops elements is handed after its arguments: their drop.
        let dropping =
            |lowering: &Self, mut handed: Vec<SwiftExpression>| -> Option<Vec<SwiftExpression>> {
                if let Some(element) = element {
                    handed.extend(lowering.glue_drop(element, span)?);
                }
                Some(handed)
            };
        let made = match operation {
            CollectionOperation::Len => receiver.member("len"),
            CollectionOperation::IsEmpty => receiver.member("isEmpty"),
            CollectionOperation::PushBack => called("pushBack", values.collect()).tried(),
            CollectionOperation::PushFront => called("pushFront", values.collect()).tried(),
            CollectionOperation::Capacity => receiver.member("capacity"),
            CollectionOperation::Reserve => called("reserve", values.collect()).tried(),
            CollectionOperation::ReserveExact => called("reserveExact", values.collect()).tried(),
            CollectionOperation::TryReserve => called("tryReserve", values.collect()),
            CollectionOperation::TryReserveExact => called("tryReserveExact", values.collect()),
            CollectionOperation::ShrinkTo => called("shrinkTo", values.collect()),
            CollectionOperation::ShrinkToFit => called("shrinkToFit", Vec::new()),
            CollectionOperation::PopBack => called("popBack", Vec::new()),
            CollectionOperation::PopFront => called("popFront", Vec::new()),
            CollectionOperation::Front => called("front", Vec::new()),
            CollectionOperation::Back => called("back", Vec::new()),
            CollectionOperation::Get => called("get", values.collect()),
            CollectionOperation::GetMut => {
                called(if objects { "get" } else { "getMut" }, values.collect())
            }
            CollectionOperation::Iter => called("iter", Vec::new()),
            CollectionOperation::IterMut => {
                called(if objects { "iter" } else { "iterMut" }, Vec::new())
            }
            CollectionOperation::Clear => called("clear", dropping(self, Vec::new())?).tried(),
            CollectionOperation::Truncate => {
                called("truncate", dropping(self, values.collect())?).tried()
            }
            CollectionOperation::Retain => {
                called("retain", dropping(self, values.collect())?).tried()
            }
            CollectionOperation::RetainMut => {
                let name = if objects { "retain" } else { "retainMut" };
                called(name, dropping(self, values.collect())?).tried()
            }
            CollectionOperation::Insert => called("insert", values.collect()).tried(),
            CollectionOperation::Remove => called("remove", values.collect()),
            CollectionOperation::Swap => called("swap", values.collect()).tried(),
            CollectionOperation::SwapRemoveFront => called("swapRemoveFront", values.collect()),
            CollectionOperation::SwapRemoveBack => called("swapRemoveBack", values.collect()),
            CollectionOperation::FrontMut => {
                called(if objects { "front" } else { "frontMut" }, Vec::new())
            }
            CollectionOperation::BackMut => {
                called(if objects { "back" } else { "backMut" }, Vec::new())
            }
            CollectionOperation::AsSlices => called("asSlices", Vec::new()),
            CollectionOperation::AsMutSlices => called("asMutSlices", Vec::new()),
            CollectionOperation::Range | CollectionOperation::RangeMut => {
                let range = arguments.get(1).map(|range| &range.ty);
                if !range.is_some_and(slice_bounds) {
                    self.module.error(
                        span,
                        "rydshift: a resolved deque range was not normalized to slice bounds",
                    );
                    return None;
                }
                let name = if operation == CollectionOperation::RangeMut && !objects {
                    "rangeMut"
                } else {
                    "range"
                };
                called(name, values.collect()).tried()
            }
            CollectionOperation::PopFrontIf => called(
                if objects {
                    "popFrontIfHeld"
                } else {
                    "popFrontIf"
                },
                values.collect(),
            )
            .tried(),
            CollectionOperation::PopBackIf => called(
                if objects {
                    "popBackIfHeld"
                } else {
                    "popBackIf"
                },
                values.collect(),
            )
            .tried(),
            // Clones of the value pushed in order, then the value; or the deque cut, then the value
            // dropped.
            CollectionOperation::Resize => {
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: `resize` without the `Clone` it clones by");
                    return None;
                };
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(SwiftExpression::Metatype(
                    self.module.witness_type(proof, span)?,
                ));
                called("resize", dropping(self, handed)?).tried()
            }
            CollectionOperation::ResizeWith => {
                called("resizeWith", dropping(self, values.collect())?).tried()
            }
            CollectionOperation::PartitionPoint => {
                called("partitionPoint", values.collect()).tried()
            }
            CollectionOperation::BinarySearchBy => {
                called("binarySearchBy", values.collect()).tried()
            }
            // By the `Ord` of what is sought, or of the key a closure makes of each element,
            // which is dropped once compared.
            CollectionOperation::BinarySearch | CollectionOperation::BinarySearchByKey => {
                let Some(proof) = call
                    .proofs
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Ord))
                else {
                    self.module.error(
                        span,
                        "rydshift: a binary search without the `Ord` it compares by",
                    );
                    return None;
                };
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(SwiftExpression::Metatype(
                    self.module.witness_type(proof, span)?,
                ));
                if operation == CollectionOperation::BinarySearch {
                    called("binarySearch", handed).tried()
                } else {
                    handed.extend(self.glue_drop(&proof.trait_ref.self_ty, span)?);
                    called("binarySearchByKey", handed).tried()
                }
            }
            // The deque gives up the elements of the range at once.
            CollectionOperation::Drain => {
                let range = arguments.get(1).map(|range| &range.ty);
                if !range.is_some_and(slice_bounds) {
                    self.module.error(
                        span,
                        "rydshift: a resolved deque drain range was not normalized to slice bounds",
                    );
                    return None;
                }
                let drained = called("drain", values.collect()).tried();
                match element {
                    Some(element) => self.module.items_dropped(drained, element, span)?,
                    None => drained,
                }
            }
            CollectionOperation::SplitOff => called("splitOff", values.collect()).tried(),
            CollectionOperation::Append => called("append", values.collect()).tried(),
            CollectionOperation::RotateLeft => called("rotateLeft", values.collect()).tried(),
            CollectionOperation::RotateRight => called("rotateRight", values.collect()).tried(),
            CollectionOperation::MakeContiguous => called("makeContiguous", Vec::new()),
            CollectionOperation::Contains => {
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: VecDeque::contains without its record");
                    return None;
                };
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(SwiftExpression::Metatype(
                    self.module.witness_type(proof, span)?,
                ));
                called("contains", handed).tried()
            }
            CollectionOperation::Extend => {
                let Some(value) = values.next() else {
                    self.module
                        .error(span, "rydshift: an `extend` without what it extends by");
                    return None;
                };
                let iterator = self.extended_iterator(value, call, arguments, span)?;
                called("extend", vec![iterator]).tried()
            }
            CollectionOperation::New
            | CollectionOperation::WithCapacity
            | CollectionOperation::WithHasher
            | CollectionOperation::WithCapacityAndHasher
            | CollectionOperation::Hasher
            | CollectionOperation::From
            | CollectionOperation::GetDisjointMut
            | CollectionOperation::GetKeyValue
            | CollectionOperation::GetOrInsertWith
            | CollectionOperation::RemoveEntry
            | CollectionOperation::ContainsKey
            | CollectionOperation::Keys
            | CollectionOperation::Values
            | CollectionOperation::IntoKeys
            | CollectionOperation::IntoValues
            | CollectionOperation::ValuesMut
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
            | CollectionOperation::Push
            | CollectionOperation::Pop
            | CollectionOperation::Peek
            | CollectionOperation::PeekMut
            | CollectionOperation::IntoSortedVec
            | CollectionOperation::IntoVec
            | CollectionOperation::ExtractIf => {
                self.module.error(
                    span,
                    format!(
                        "rydshift: the resolver handed VecDeque lowering an unrelated `{operation:?}` operation"
                    ),
                );
                return None;
            }
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }

    pub(super) fn deque_function(
        &mut self,
        function: CollectionFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        let mut values = values.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a function of a collection without what it is called on",
            );
            return None;
        };
        let made = match function {
            CollectionFunction::From(_) | CollectionFunction::Collect(_) => {
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                let iterator = self.iterator_of(receiver, iterable, &call.proofs, span)?;
                self.gathered_collection(iterator, output, &call.proofs, call.layouts, span)?
            }
            CollectionFunction::IntoIter(_) => {
                let given_up = receiver.member("intoIter").call(Vec::new());
                match element_of(arguments.first()) {
                    Some(element) => self.module.items_dropped(given_up, element, span)?,
                    None => given_up,
                }
            }
            CollectionFunction::Index(_) => receiver.member("index").call(values.collect()).tried(),
            CollectionFunction::OrInsert(_)
            | CollectionFunction::AndModify(_)
            | CollectionFunction::OrDefault(_)
            | CollectionFunction::OrInsertWith(_)
            | CollectionFunction::OrInsertWithKey(_)
            | CollectionFunction::EntryKey(_)
            | CollectionFunction::InsertEntry(_)
            | CollectionFunction::OccupiedGet(_)
            | CollectionFunction::OccupiedGetMut(_)
            | CollectionFunction::OccupiedInsert(_)
            | CollectionFunction::OccupiedRemove(_)
            | CollectionFunction::OccupiedRemoveEntry(_)
            | CollectionFunction::VacantIntoKey(_)
            | CollectionFunction::CollectOption(_)
            | CollectionFunction::CollectResult(_)
            | CollectionFunction::ReverseNew
            | CollectionFunction::WrappingNew
            | CollectionFunction::SaturatingNew
            | CollectionFunction::AssertUnwindSafeNew
            | CollectionFunction::PeekMutPop
            | CollectionFunction::PeekMutRefresh => {
                self.module.error(
                    span,
                    format!(
                        "rydshift: the resolver handed VecDeque lowering an unrelated `{function:?}` function"
                    ),
                );
                return None;
            }
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }
}
