//! `Vec`, and what `vec!` is made of.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use crate::runtime::Runtime;
use crate::types::{changed_in_place, mutable_reference_is_object};
use spliced::Splicing;

mod spliced;

/// Whether a value of `ty` is a range of `usize` the runtime's `SliceBounds` reads, as a `drain`
/// takes one: any range of the standard library's, `..` among them.
pub(super) fn slice_bounds(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::RangeFull, _))
        || matches!(
            ty,
            Type::Std(
                StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::RangeTo
                    | StdType::RangeToInclusive
                    | StdType::RangeView,
                bounds
            ) if matches!(bounds.as_slice(), [Type::Int(IntType::Usize)])
        )
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn vec_call(
        &mut self,
        function: VecFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        ty: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if function == VecFunction::Extend {
            return self.extend_call(call, arguments, ty, span, out);
        }
        let made = |lowering: &mut Self| -> Option<SwiftExpression> {
            Some(SwiftExpression::TypeName(lowering.ty(ty, span)?))
        };
        // What drops an element a method removes, where the elements have glue.
        let element_drop = match arguments.first().map(|vector| vector.ty.peel_references()) {
            Some(Type::Std(StdType::Vec, elements))
                if matches!(
                    function,
                    VecFunction::Truncate
                        | VecFunction::Clear
                        | VecFunction::Retain
                        | VecFunction::RetainMut
                        | VecFunction::Dedup
                        | VecFunction::DedupBy
                        | VecFunction::DedupByKey
                        | VecFunction::ResizeWith
                        | VecFunction::Splice
                ) && let Some(element) = elements.first() =>
            {
                self.glue_drop(element, span)?
            }
            Some(_) | None => None,
        };
        let mut values = self.operands(arguments.iter(), out)?;
        let owned = if matches!(
            function,
            VecFunction::DedupByKey
                | VecFunction::Retain
                | VecFunction::RetainMut
                | VecFunction::DedupBy
                | VecFunction::ResizeWith
        ) {
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?
        } else {
            Vec::new()
        };
        let mut values = values.into_iter();
        let mut receiver = || {
            let receiver = values.next();
            if receiver.is_none() {
                self.module
                    .error(span, "rydshift: a method of a vector without the vector");
            }
            receiver
        };
        let made = match function {
            VecFunction::New => {
                let growth = self.vec_growth(call.layouts, span)?;
                made(self)?.call_labelled("growth", growth)
            }
            VecFunction::WithCapacity => {
                let capacity = receiver()?;
                let growth = self.vec_growth(call.layouts, span)?;
                made(self)?
                    .member("withCapacity")
                    .call(vec![capacity, growth])
                    .tried()
            }
            // A box of nothing written yet, which `vec![a, b]` moves its array into: the array,
            // which the vector is made of.
            VecFunction::BoxNewUninit => {
                made(self)?.call(vec![SwiftExpression::Literal(Literal::Nil)])
            }
            VecFunction::WriteBoxViaMove => {
                receiver()?;
                let Some(array) = values.next() else {
                    self.module
                        .error(span, "rydshift: a box written with nothing");
                    return None;
                };
                if matches!(ty, Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Std(StdType::MaybeUninit, _))))
                {
                    array
                } else {
                    made(self)?.call(vec![array])
                }
            }
            VecFunction::BoxIntoVec => {
                let array = receiver()?;
                let growth = self.vec_growth(call.layouts, span)?;
                made(self)?.call_with(vec![
                    Argument {
                        label: Some("elements".to_owned()),
                        value: array,
                    },
                    Argument {
                        label: Some("growth".to_owned()),
                        value: growth,
                    },
                ])
            }
            VecFunction::Len => receiver()?.member("len"),
            VecFunction::IsEmpty => receiver()?.member("isEmpty"),
            VecFunction::Push => {
                let vector = receiver()?;
                vector.member("push").call(values.collect()).tried()
            }
            VecFunction::Capacity => receiver()?.member("capacity"),
            VecFunction::Reserve | VecFunction::ReserveExact => {
                let vector = receiver()?;
                let method = if function == VecFunction::Reserve {
                    "reserve"
                } else {
                    "reserveExact"
                };
                vector.member(method).call(values.collect()).tried()
            }
            // A reservation that may fail reports it, and never panics.
            VecFunction::TryReserve => receiver()?.member("tryReserve").call(values.collect()),
            VecFunction::TryReserveExact => {
                receiver()?.member("tryReserveExact").call(values.collect())
            }
            VecFunction::ShrinkToFit => receiver()?.member("shrinkToFit").call(Vec::new()),
            // A boxed slice is its elements, which the vector made of them holds no more than.
            VecFunction::IntoVec => {
                let slice = receiver()?.member("value");
                let growth = self.vec_growth(call.layouts, span)?;
                made(self)?.call_with(vec![
                    Argument {
                        label: Some("elements".to_owned()),
                        value: SwiftExpression::TypeName(SwiftType::named("Swift", &["Array"]))
                            .call(vec![slice]),
                    },
                    Argument {
                        label: Some("growth".to_owned()),
                        value: growth,
                    },
                ])
            }
            VecFunction::ShrinkTo => {
                let vector = receiver()?;
                vector.member("shrinkTo").call(values.collect())
            }
            VecFunction::Pop => receiver()?.member("pop").call(Vec::new()),
            VecFunction::Clear => match element_drop {
                Some(dropping) => receiver()?.member("clear").call(vec![dropping]).tried(),
                None => receiver()?.member("clear").call(Vec::new()),
            },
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
                match element_drop {
                    Some(dropping) => vector
                        .member("truncate")
                        .call(values.chain([dropping]).collect())
                        .tried(),
                    None => vector.member("truncate").call(values.collect()),
                }
            }
            // `to_vec` is a slice's: a vector of each element's clone, those made dropped where a
            // later one panics.
            VecFunction::ToVec => {
                let Some(Type::Slice(element)) =
                    arguments.first().map(|slice| slice.ty.peel_references())
                else {
                    self.module.error(
                        span,
                        "rydshift: a resolved slice `to_vec` call has no slice receiver",
                    );
                    return None;
                };
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: `to_vec` without the `Clone` it clones by");
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let dropping = self.glue_drop(element, span)?;
                let slice = receiver()?;
                let growth = self.vec_growth(call.layouts, span)?;
                let mut handed = vec![slice, SwiftExpression::Metatype(witness), growth];
                handed.extend(dropping);
                made(self)?.member("cloned").call(handed).tried()
            }
            // `iter` of an array or a slice, and `into_iter` of a vector: its elements.
            VecFunction::Iter | VecFunction::IntoIter => {
                let (Some(value), Some(iterable)) = (receiver(), arguments.first()) else {
                    return None;
                };
                return self.iterator_of(value, &iterable.ty, &call.proofs, span);
            }
            // What a box held, borrowed for good: the box, which nothing else names, is the place.
            VecFunction::BoxLeak => {
                let value = receiver()?;
                let held = match arguments.first().map(|argument| &argument.ty) {
                    Some(Type::Std(StdType::Box, held)) => held.first(),
                    Some(_) | None => None,
                };
                match held {
                    // A box of a function is its `Owning`, which is its own mutable borrow.
                    Some(held) if self.module.callable_signature(held).is_some() => value,
                    Some(held) if mutable_reference_is_object(held) => value.member("value"),
                    Some(Type::Slice(_)) => Runtime::MutSlice.value().call_labelled("boxed", value),
                    Some(held) => {
                        let leaked = self.fresh("leaked");
                        out.push(Statement::Let {
                            name: leaked.clone(),
                            ty: None,
                            value: Some(value),
                        });
                        self.place_reference(SwiftExpression::Name(leaked).member("value"), held, span)?
                    }
                    None => {
                        self.module.error(span, "rydshift: Box::leak of what is no box");
                        return None;
                    }
                }
            }
            // A box of a function is the function's `Owning`, which a closure that owns a value
            // with glue is already.
            VecFunction::BoxNew => {
                let value = receiver()?;
                match arguments.first().map(|argument| &argument.ty) {
                    Some(held) if self.module.callable_signature(held).is_some() => {
                        if self.module.is_owning(held) {
                            value
                        } else {
                            crate::runtime::owning::owning_of(value)
                        }
                    }
                    _ => made(self)?.call(vec![value]),
                }
            }
            // A value with glue is dropped where no element takes it, and with the clones made
            // where one panics.
            VecFunction::FromElem => {
                let Some(element) = arguments.first() else {
                    self.module
                        .error(span, "rydshift: `vec![value; n]` without its value");
                    return None;
                };
                let dropping = self.glue_drop(&element.ty, span)?;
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
                let growth = self.vec_growth(call.layouts, span)?;
                let mut handed = vec![value, count, SwiftExpression::Metatype(witness), growth];
                handed.extend(dropping);
                made(self)?.member("fromElem").call(handed).tried()
            }
            // A boxed slice is a box of the elements.
            VecFunction::AsSlice if matches!(ty, Type::Std(StdType::Box, _)) => {
                let elements = SwiftExpression::Whole(Box::new(receiver()?.member("elements")));
                made(self)?.call(vec![elements])
            }
            // A mutable borrow of a vector as a slice writes back to the vector, as `as_mut_slice`
            // and a leaked vector are.
            VecFunction::AsSlice
                if matches!(ty, Type::Reference { mutable: true, pointee } if matches!(&**pointee, Type::Slice(_))) =>
            {
                Runtime::MutSlice.value().call_labelled("vector", receiver()?)
            }
            // A shared borrow of a vector as a slice is a view of its elements.
            VecFunction::AsSlice => {
                SwiftExpression::Whole(Box::new(receiver()?.member("elements")))
            }
            // A boxed slice owns the vector's elements at their current length.
            VecFunction::IntoBoxedSlice => made(self)?.call(vec![SwiftExpression::Whole(
                Box::new(receiver()?.member("elements")),
            )]),
            // An element an object of the runtime's is what a `&mut` of it is.
            VecFunction::RetainMut => {
                let changed = arguments.first().is_some_and(|vector| {
                    matches!(vector.ty.peel_references(), Type::Std(StdType::Vec, elements)
                        if elements.first().is_some_and(changed_in_place))
                });
                let vector = receiver()?;
                let method = if changed { "retain" } else { "retainMut" };
                vector
                    .member(method)
                    .call(values.chain(element_drop).collect())
                    .tried()
            }
            VecFunction::Dedup | VecFunction::DedupByKey => {
                // A `&mut` of an object of the runtime's is the object itself.
                let objects = arguments.first().is_some_and(|vector| {
                    matches!(vector.ty.peel_references(), Type::Std(StdType::Vec, elements)
                        if elements.first().is_some_and(changed_in_place))
                });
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
                } else if objects {
                    "dedupByKeyValue"
                } else {
                    "dedupByKey"
                };
                // The keys `dedup_by_key` makes are dropped as Rust's temporaries are.
                let key_drop = match arguments.get(1).map(|keyer| &keyer.ty) {
                    Some(Type::Function { output, .. }) if function == VecFunction::DedupByKey => {
                        self.glue_drop(output, span)?
                    }
                    Some(_) | None => None,
                };
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(SwiftExpression::Metatype(witness));
                match (element_drop, key_drop) {
                    (dropping, Some(dropping_key)) => {
                        handed.push(dropping.unwrap_or(SwiftExpression::Literal(Literal::Nil)));
                        handed.push(dropping_key);
                    }
                    (dropping, None) => handed.extend(dropping),
                }
                vector.member(method).call(handed).tried()
            }
            VecFunction::Retain => {
                let vector = receiver()?;
                vector
                    .member("retain")
                    .call(values.chain(element_drop).collect())
                    .tried()
            }
            VecFunction::Extend => {
                let is_vector = arguments.first().is_some_and(|receiver| {
                    matches!(receiver.ty.peel_references(), Type::Std(StdType::Vec, _))
                });
                if !is_vector {
                    self.module.error(
                        span,
                        "rydshift: a resolved standard vector extension has no vector receiver",
                    );
                    return None;
                }
                let vector = receiver()?;
                let (Some(iterable), Some(value)) = (arguments.get(1), values.next()) else {
                    self.module
                        .error(span, "rydshift: an `extend` without what it extends by");
                    return None;
                };
                let iterator = self.iterator_of(value, &iterable.ty, &call.proofs, span)?;
                vector.member("extend").call(vec![iterator]).tried()
            }
            // The vector gives up the elements of the range at once.
            VecFunction::Drain => {
                let element = match arguments.first().map(|vector| vector.ty.peel_references()) {
                    Some(Type::Std(StdType::Vec, elements)) => elements.first(),
                    Some(_) | None => None,
                };
                let (Some(element), Some(range)) = (element, arguments.get(1)) else {
                    self.module.error(
                        span,
                        "rydshift: a resolved vector drain has no vector receiver or range",
                    );
                    return None;
                };
                if !slice_bounds(&range.ty) {
                    self.module.error(
                        span,
                        "rydshift: a resolved vector drain range was not normalized to slice bounds",
                    );
                    return None;
                }
                let vector = receiver()?;
                let drained = vector.member("drain").call(values.collect()).tried();
                self.module.items_dropped(drained, element, span)?
            }
            // A clone of each element, pushed in order.
            VecFunction::ExtendFromSlice => {
                let Some(proof) = call.proofs.first() else {
                    self.module.error(
                        span,
                        "rydshift: `extend_from_slice` without the `Clone` it clones by",
                    );
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let vector = receiver()?;
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(SwiftExpression::Metatype(witness));
                vector.member("extendFromSlice").call(handed).tried()
            }
            VecFunction::SwapRemove => {
                let vector = receiver()?;
                vector.member("swapRemove").call(values.collect()).tried()
            }
            VecFunction::SplitOff => {
                let vector = receiver()?;
                vector.member("splitOff").call(values.collect()).tried()
            }
            // A `&mut` of an element is its place, or the element where it is an object of the
            // runtime's.
            VecFunction::DedupBy => {
                let objects = arguments.first().is_some_and(|vector| {
                    matches!(vector.ty.peel_references(), Type::Std(StdType::Vec, elements)
                        if elements.first().is_some_and(changed_in_place))
                });
                let vector = receiver()?;
                let method = if objects { "dedupByValue" } else { "dedupBy" };
                vector
                    .member(method)
                    .call(values.chain(element_drop).collect())
                    .tried()
            }
            // The range checked, then the replacements made an iterator, which the splice's drop
            // puts in place of what it took (`Splice`); a range that panics drops them unmade.
            VecFunction::Splice => {
                let vector = receiver()?;
                let splicing = Splicing {
                    vector,
                    handed: values.collect(),
                    element_drop,
                };
                return self.spliced(splicing, arguments, call, span, out);
            }
            // Clones of the value pushed in order, then the value; or the tail cut and dropped,
            // then the value. A value with glue is dropped as Rust's drops it.
            VecFunction::Resize => {
                let Some(value) = arguments.get(2) else {
                    self.module
                        .error(span, "rydshift: `resize` without the value it fills with");
                    return None;
                };
                let dropping = self.glue_drop(&value.ty, span)?;
                let Some(proof) = call.proofs.first() else {
                    self.module
                        .error(span, "rydshift: `resize` without the `Clone` it clones by");
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let vector = receiver()?;
                let mut handed: Vec<SwiftExpression> = values.collect();
                handed.push(SwiftExpression::Metatype(witness));
                handed.extend(dropping);
                vector.member("resize").call(handed).tried()
            }
            // What the closure gives pushed in order, or the tail cut and dropped in order.
            VecFunction::ResizeWith => {
                let vector = receiver()?;
                vector
                    .member("resizeWith")
                    .call(values.chain(element_drop).collect())
                    .tried()
            }
        };
        self.dropping_owned_after_made(made, owned, ty, span)
    }
}
