//! `LinkedList`: each method the runtime's, which lends an element that is an object as itself.
//! One that drops elements is handed their drop, where they have glue.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

/// The type of what the list `receiver` is of holds.
fn element_of(receiver: Option<&Expression>) -> Option<&Type> {
    if let Some(Type::Std(StdType::LinkedList, parts)) =
        receiver.map(|list| list.ty.peel_references())
    {
        parts.first()
    } else {
        None
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn list_method(
        &mut self,
        operation: CollectionOperation,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(arguments.iter(), out)?;
        if operation == CollectionOperation::New {
            return Some(SwiftExpression::TypeName(self.ty(output, span)?).call(Vec::new()));
        }
        let mut values = values;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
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
            CollectionOperation::IsEmpty => called("isEmpty", Vec::new()),
            CollectionOperation::PushBack => called("pushBack", values.collect()),
            CollectionOperation::PushFront => called("pushFront", values.collect()),
            CollectionOperation::PopBack => called("popBack", Vec::new()),
            CollectionOperation::PopFront => called("popFront", Vec::new()),
            CollectionOperation::Front => called("front", Vec::new()),
            CollectionOperation::Back => called("back", Vec::new()),
            CollectionOperation::FrontMut => {
                called(if objects { "front" } else { "frontMut" }, Vec::new())
            }
            CollectionOperation::BackMut => {
                called(if objects { "back" } else { "backMut" }, Vec::new())
            }
            CollectionOperation::Iter => called("iter", Vec::new()),
            CollectionOperation::IterMut => {
                called(if objects { "iter" } else { "iterMut" }, Vec::new())
            }
            CollectionOperation::Clear => called("clear", dropping(self, Vec::new())?).tried(),
            // A list's `retain` lends each element mutably, as a `retain_mut` does.
            CollectionOperation::Retain | CollectionOperation::RetainMut => {
                let name = if objects { "retain" } else { "retainMut" };
                called(name, dropping(self, values.collect())?).tried()
            }
            CollectionOperation::ExtractIf => called(
                if objects {
                    "extractIfValue"
                } else {
                    "extractIf"
                },
                values.collect(),
            ),
            CollectionOperation::Remove => called("remove", values.collect()).tried(),
            CollectionOperation::SplitOff => called("splitOff", values.collect()).tried(),
            CollectionOperation::Append => called("append", values.collect()),
            CollectionOperation::Contains => {
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: LinkedList::contains without its record");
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
            | CollectionOperation::Capacity
            | CollectionOperation::Reserve
            | CollectionOperation::ReserveExact
            | CollectionOperation::TryReserve
            | CollectionOperation::TryReserveExact
            | CollectionOperation::ShrinkTo
            | CollectionOperation::ShrinkToFit
            | CollectionOperation::Hasher
            | CollectionOperation::From
            | CollectionOperation::Insert
            | CollectionOperation::Get
            | CollectionOperation::GetMut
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
            | CollectionOperation::Drain
            | CollectionOperation::Entry
            | CollectionOperation::Union
            | CollectionOperation::Intersection
            | CollectionOperation::Difference
            | CollectionOperation::SymmetricDifference
            | CollectionOperation::IsSubset
            | CollectionOperation::IsSuperset
            | CollectionOperation::IsDisjoint
            | CollectionOperation::Range
            | CollectionOperation::RangeMut
            | CollectionOperation::First
            | CollectionOperation::Last
            | CollectionOperation::FirstKeyValue
            | CollectionOperation::LastKeyValue
            | CollectionOperation::PopFirst
            | CollectionOperation::PopLast
            | CollectionOperation::RotateLeft
            | CollectionOperation::RotateRight
            | CollectionOperation::Truncate
            | CollectionOperation::MakeContiguous
            | CollectionOperation::Push
            | CollectionOperation::Pop
            | CollectionOperation::Peek
            | CollectionOperation::PeekMut
            | CollectionOperation::IntoSortedVec
            | CollectionOperation::IntoVec
            | CollectionOperation::AsSlices
            | CollectionOperation::AsMutSlices
            | CollectionOperation::Swap
            | CollectionOperation::SwapRemoveFront
            | CollectionOperation::SwapRemoveBack
            | CollectionOperation::Resize
            | CollectionOperation::ResizeWith
            | CollectionOperation::BinarySearch
            | CollectionOperation::BinarySearchBy
            | CollectionOperation::BinarySearchByKey
            | CollectionOperation::PartitionPoint
            | CollectionOperation::PopFrontIf
            | CollectionOperation::PopBackIf => {
                self.module.error(
                    span,
                    format!(
                        "rydshift: the resolver handed LinkedList lowering an unrelated `{operation:?}` operation"
                    ),
                );
                return None;
            }
        };
        self.dropping_owned_after_made(made, owned, output, span)
    }

    pub(super) fn list_function(
        &mut self,
        function: CollectionFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a function of a collection without what it is called on",
            );
            return None;
        };
        match function {
            CollectionFunction::From(_) | CollectionFunction::Collect(_) => {
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                let iterator = self.iterator_of(receiver, iterable, &call.proofs, span)?;
                self.gathered_collection(iterator, output, &call.proofs, call.layouts, span)
            }
            CollectionFunction::IntoIter(_) => {
                let given_up = receiver.member("intoIter").call(Vec::new());
                match element_of(arguments.first()) {
                    Some(element) => self.module.items_dropped(given_up, element, span),
                    None => Some(given_up),
                }
            }
            CollectionFunction::Index(_)
            | CollectionFunction::OrInsert(_)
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
                        "rydshift: the resolver handed LinkedList lowering an unrelated `{function:?}` function"
                    ),
                );
                None
            }
        }
    }
}
