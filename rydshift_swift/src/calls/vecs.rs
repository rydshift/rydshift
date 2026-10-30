//! `Vec`, and what `vec!` is made of.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn vec_call(
        &mut self,
        function: VecFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let made = |lowering: &mut Self| -> Option<SwiftExpression> {
            Some(SwiftExpression::TypeName(lowering.ty(ty, span)?))
        };
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let mut receiver = || {
            let receiver = values.next();
            if receiver.is_none() {
                self.module
                    .error(span, "rydshift: a method of a vector without the vector");
            }
            receiver
        };
        Some(match function {
            VecFunction::New => made(self)?.call(Vec::new()),
            VecFunction::WithCapacity => {
                let capacity = receiver()?;
                made(self)?.member("withCapacity").call(vec![capacity])
            }
            // `vec![a, b]` is `into_vec` of a box the array is moved into: the array, which
            // the vector is made of.
            VecFunction::BoxNewUninit => SwiftExpression::Tuple(Vec::new()),
            VecFunction::WriteBoxViaMove => {
                receiver()?;
                let Some(array) = values.next() else {
                    self.module
                        .error(span, "rydshift: a box written with nothing");
                    return None;
                };
                array
            }
            VecFunction::BoxIntoVec => {
                let array = receiver()?;
                made(self)?.call_labelled("elements", array)
            }
            VecFunction::Len => receiver()?.member("len"),
            VecFunction::IsEmpty => receiver()?.member("isEmpty"),
            VecFunction::Push => {
                let vector = receiver()?;
                vector.member("push").call(values.collect())
            }
            VecFunction::Pop => receiver()?.member("pop").call(Vec::new()),
            VecFunction::Clear => receiver()?.member("clear").call(Vec::new()),
            // `first` is a slice's.
            VecFunction::First => receiver()?.member("first"),
            VecFunction::Insert => {
                let vector = receiver()?;
                vector.member("insert").call(values.collect()).tried()
            }
            VecFunction::Remove => {
                let vector = receiver()?;
                vector.member("remove").call(values.collect()).tried()
            }
            VecFunction::Truncate => {
                let vector = receiver()?;
                vector.member("truncate").call(values.collect())
            }
            // `to_vec` is a slice's: a vector of each element's clone.
            VecFunction::ToVec => {
                let Some(Type::Slice(element)) =
                    arguments.first().map(|slice| slice.ty.peel_references())
                else {
                    return self.module.unsupported(Some(span), "`to_vec` of this type");
                };
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: `to_vec` without the `Clone` it clones by");
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
                let slice = receiver()?;
                SwiftExpression::TypeName(slices)
                    .member("toVec")
                    .call(vec![slice, SwiftExpression::Metatype(witness)])
                    .tried()
            }
            // `iter` of an array or a slice, and `into_iter` of a vector: its elements.
            VecFunction::Iter | VecFunction::IntoIter => {
                let (Some(value), Some(iterable)) = (receiver(), arguments.first()) else {
                    return None;
                };
                return self.iterator_of(value, &iterable.ty, &call.proofs, span);
            }
            // A box of a function is the function's `Owning`, which a closure that owns a value
            // with glue is already.
            VecFunction::BoxNew => {
                let value = receiver()?;
                match arguments.first().map(|argument| &argument.ty) {
                    Some(Type::Function { captures, .. }) if self.module.owns(captures) => value,
                    Some(Type::Function { .. }) => crate::runtime::owning_of(value),
                    _ => made(self)?.call(vec![value]),
                }
            }
            // The value given is dropped where no element takes it, which generated code a
            // runtime function cannot call.
            VecFunction::FromElem => {
                let Some(element) = arguments.first() else {
                    self.module
                        .error(span, "rydshift: `vec![value; n]` without its value");
                    return None;
                };
                if self.module.has_glue(&element.ty, span)? {
                    return self
                        .module
                        .unsupported(Some(span), "`vec![value; n]` of a value with a destructor");
                }
                let Some(proof) = call.proofs.first() else {
                    self.module.error(
                        span,
                        "rydshift: `vec![value; n]` without the `Clone` it clones by",
                    );
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let value = receiver()?;
                let Some(count) = values.next() else {
                    self.module
                        .error(span, "rydshift: `vec![value; n]` without its count");
                    return None;
                };
                made(self)?
                    .member("fromElem")
                    .call(vec![value, count, SwiftExpression::Metatype(witness)])
                    .tried()
            }
            // A shared borrow of a vector as a slice is a view of its elements.
            VecFunction::AsSlice => {
                SwiftExpression::Whole(Box::new(receiver()?.member("elements")))
            }
            // An element an object of the runtime's is what a `&mut` of it is.
            VecFunction::RetainMut => {
                self.refuse_owning(arguments, span)?;
                let changed = arguments.first().is_some_and(|vector| {
                    matches!(vector.ty.peel_references(), Type::Std(StdType::Vec, elements)
                        if elements.first().is_some_and(changed_in_place))
                });
                let vector = receiver()?;
                let method = if changed { "retain" } else { "retainMut" };
                vector.member(method).call(values.collect()).tried()
            }
            VecFunction::Dedup | VecFunction::DedupByKey => {
                self.refuse_owning(arguments, span)?;
                // The runtime hands `dedup_by_key`'s closure a `MutRef` of each element's place.
                let objects = arguments.first().is_some_and(|vector| {
                    matches!(vector.ty.peel_references(), Type::Std(StdType::Vec, elements)
                        if elements.first().is_some_and(changed_in_place))
                });
                if function == VecFunction::DedupByKey && objects {
                    return self.module.unsupported(
                        Some(span),
                        "`dedup_by_key` of a vector of the runtime's objects",
                    );
                }
                let Some(proof) = call
                    .proofs
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq))
                else {
                    self.module.error(
                        span,
                        "rydshift: a dedup without the `PartialEq` it compares by",
                    );
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let vector = receiver()?;
                let method = if function == VecFunction::Dedup {
                    "dedup"
                } else {
                    "dedupByKey"
                };
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(SwiftExpression::Metatype(witness));
                vector.member(method).call(handed).tried()
            }
            VecFunction::Retain => {
                self.refuse_owning(arguments, span)?;
                let vector = receiver()?;
                vector.member("retain").call(values.collect()).tried()
            }
            VecFunction::SwapRemove
            | VecFunction::Drain
            | VecFunction::Splice
            | VecFunction::Extend
            | VecFunction::ExtendFromSlice
            | VecFunction::SplitOff
            | VecFunction::Resize
            | VecFunction::ResizeWith
            | VecFunction::DedupBy => {
                return self.module.unsupported(
                    Some(span),
                    &format!("the standard library's `Vec::{function:?}`"),
                );
            }
        })
    }
}
