//! `VecDeque`: each method the runtime's.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionFunction;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

/// Whether the deque `receiver` is of holds objects, which a `&mut` of is the object.
fn holds_objects(receiver: Option<&Expression>) -> bool {
    match receiver.map(|deque| deque.ty.peel_references()) {
        Some(Type::Std(StdType::VecDeque, parts)) => parts.first().is_some_and(changed_in_place),
        Some(_) | None => false,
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
        let values = self.operands(arguments.iter(), out)?;
        if operation == CollectionOperation::New {
            return Some(SwiftExpression::TypeName(self.ty(output, span)?).call(Vec::new()));
        }
        if operation == CollectionOperation::WithCapacity {
            return Some(
                SwiftExpression::TypeName(self.ty(output, span)?)
                    .member("withCapacity")
                    .call(values),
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
        let objects = holds_objects(arguments.first());
        let called =
            |name: &str, handed: Vec<SwiftExpression>| receiver.clone().member(name).call(handed);
        Some(match operation {
            CollectionOperation::Len => receiver.member("len"),
            CollectionOperation::IsEmpty => receiver.member("isEmpty"),
            CollectionOperation::PushBack => called("pushBack", values.collect()),
            CollectionOperation::PushFront => called("pushFront", values.collect()),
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
            CollectionOperation::Clear => called("clear", Vec::new()),
            CollectionOperation::Truncate => called("truncate", values.collect()),
            CollectionOperation::Retain => called("retain", values.collect()).tried(),
            CollectionOperation::SplitOff => called("splitOff", values.collect()).tried(),
            CollectionOperation::Append => called("append", values.collect()),
            CollectionOperation::RotateLeft => called("rotateLeft", values.collect()).tried(),
            CollectionOperation::RotateRight => called("rotateRight", values.collect()).tried(),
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
                let (Some(iterable), Some(value)) = (arguments.get(1), values.next()) else {
                    self.module
                        .error(span, "rydshift: an `extend` without what it extends by");
                    return None;
                };
                let iterator = self.iterator_of(value, &iterable.ty, &call.proofs, span)?;
                called("extend", vec![iterator]).tried()
            }
            CollectionOperation::New
            | CollectionOperation::WithCapacity
            | CollectionOperation::WithHasher
            | CollectionOperation::WithCapacityAndHasher
            | CollectionOperation::Capacity
            | CollectionOperation::Reserve
            | CollectionOperation::ShrinkTo
            | CollectionOperation::ShrinkToFit
            | CollectionOperation::Hasher
            | CollectionOperation::From
            | CollectionOperation::Insert
            | CollectionOperation::GetOrInsertWith
            | CollectionOperation::Remove
            | CollectionOperation::RemoveEntry
            | CollectionOperation::ContainsKey
            | CollectionOperation::Keys
            | CollectionOperation::Values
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
            | CollectionOperation::First
            | CollectionOperation::Last
            | CollectionOperation::FirstKeyValue
            | CollectionOperation::LastKeyValue
            | CollectionOperation::PopFirst
            | CollectionOperation::PopLast
            | CollectionOperation::MakeContiguous
            | CollectionOperation::Push
            | CollectionOperation::Pop
            | CollectionOperation::Peek
            | CollectionOperation::IntoSortedVec
            | CollectionOperation::IntoVec => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `VecDeque::{operation:?}`"),
                );
            }
        })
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
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let Some(receiver) = values.next() else {
            self.module.error(
                span,
                "rydshift: a function of a collection without what it is called on",
            );
            return None;
        };
        Some(match function {
            CollectionFunction::From(_) | CollectionFunction::Collect(_) => {
                let iterable = arguments.first().map(|iterable| &iterable.ty)?;
                let iterator = self.iterator_of(receiver, iterable, &call.proofs, span)?;
                self.gathered_collection(iterator, output, &call.proofs, call.layouts, span)?
            }
            CollectionFunction::IntoIter(_) => receiver.member("intoIter").call(Vec::new()),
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
            | CollectionFunction::ReverseNew => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `{function:?}`"),
                );
            }
        })
    }
}
