//! Vec, array, and slice standard-library calls.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::{CollectionCall, CollectionOperation};
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::IterMethod;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::vec::VecMethod;
use super::super::types::boxed::boxed_mutable_reference;
use super::accumulation::streams::stream_extension;

/// The element type of a vector, an array or a slice, behind any references.
pub(crate) fn element_of(ty: &Type) -> Option<&Type> {
    match ty.peel_references() {
        Type::Array { element, .. } | Type::Slice(element) => Some(element),
        Type::Std(StdType::Vec, arguments) => arguments.first(),
        _ => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn vec_call(
        &self,
        function: VecFunction,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        // An impl of `Extend` of references steps what it is handed through an adapter first.
        let values = if function == VecFunction::Extend {
            self.referenced_items(impls, arguments, values, span)
        } else {
            values
        };
        // A string is extended by its own `Extend`, which writes the text back.
        if function == VecFunction::Extend
            && arguments.first().is_some_and(|receiver| {
                matches!(receiver.ty.peel_references(), Type::Std(StdType::String, _))
            })
        {
            return self.string_extended(arguments, values, span);
        }
        if function == VecFunction::Extend
            && let Some(Type::Tuple(fields)) = arguments
                .first()
                .map(|receiver| receiver.ty.peel_references())
        {
            let mut values = values;
            let (Some(target), Some(items)) = (values.next(), values.next()) else {
                return self.rejected(span, "rydshift: a tuple extension without its operands");
            };
            let Some(Type::Tuple(item_fields)) = arguments
                .get(1)
                .and_then(|iterable| extended_item(&iterable.ty))
            else {
                return self.rejected(span, "rydshift: a tuple extended by a non-tuple item");
            };
            let records = fields
                .iter()
                .zip(&item_fields)
                .filter_map(|(field, item)| {
                    let synthesized;
                    let proof = if let Some(proof) = extend_proof(impls, field, item) {
                        proof
                    } else {
                        synthesized = Proof::standard_extend(field.clone(), item.clone());
                        &synthesized
                    };
                    self.trait_record(proof, span)
                })
                .collect::<Vec<_>>();
            if records.len() != fields.len() {
                return self.rejected(
                    span,
                    "rydshift: a tuple's `Extend` without each field's impl",
                );
            }
            let iterated = self
                .js
                .call(self.runtime_member(RuntimeValue::Iter, "from"), [items]);
            return self.js.call(
                self.runtime_member(RuntimeValue::Iter, IterMethod::ExtendTuple.as_str()),
                [
                    iterated,
                    self.js.call(self.runtime(RuntimeValue::Deref), [target]),
                    self.js.array(records),
                    self.glues_of(&item_fields),
                ],
            );
        }
        // A stream is extended by the runtime's own `Extend`.
        if function == VecFunction::Extend
            && let Some(taken) = stream_extension(impls)
        {
            let mut values = values;
            let (Some(target), Some(items)) = (values.next(), values.next()) else {
                return self.rejected(span, "rydshift: a stream extension without its operands");
            };
            return self.stream_extended(taken, target, items);
        }
        // `()` extends by units, each of which its `for_each` takes and drops.
        if function == VecFunction::Extend
            && arguments
                .first()
                .is_some_and(|receiver| *receiver.ty.peel_references() == Type::Unit)
        {
            let mut values = values;
            let (Some(target), Some(items)) = (values.next(), values.next()) else {
                return self.rejected(span, "rydshift: a unit extension without its operands");
            };
            let iterated = self
                .js
                .call(self.runtime_member(RuntimeValue::Iter, "from"), [items]);
            let collected = self.js.call(
                self.runtime_member(RuntimeValue::Iter, IterMethod::ExtendUnit.as_str()),
                [iterated],
            );
            return if is_inert(&target) {
                collected
            } else {
                self.js.sequence([target, collected])
            };
        }
        let mut values: Vec<JsExpression<'a>> = values.collect();
        // An option or a result is extended by as an iterator of what it holds.
        if function == VecFunction::Extend
            && let (Some(iterable), Some(value)) = (arguments.get(1), values.get_mut(1))
        {
            let taken = std::mem::replace(value, self.js.null());
            *value = self.other_iterator(taken, iterable.ty.peel_references());
        }
        if function == VecFunction::Extend
            && let Some(kind) = arguments
                .first()
                .and_then(|receiver| CollectionKind::of(&receiver.ty))
        {
            let call = CollectionCall {
                kind,
                operation: CollectionOperation::Extend,
            };
            return self.collection_method(call, impls, None, arguments, values, span);
        }
        let receiver_ty = arguments.first().map(|receiver| &receiver.ty);
        // What a box is made of is no receiver: a reference is what the box holds.
        if let (Some(receiver_ty), Some(receiver)) = (receiver_ty, values.first_mut())
            && function != VecFunction::BoxNew
            && matches!(
                receiver_ty,
                Type::Reference { mutable: true, pointee }
                    if boxed_mutable_reference(pointee, self.index)
            )
        {
            let taken = std::mem::replace(receiver, self.js.null());
            *receiver = self.js.member(taken, ReferenceField::Value.as_str());
        }
        // Room is granted, and refused where the layout of the elements cannot hold it.
        if matches!(
            function,
            VecFunction::WithCapacity
                | VecFunction::Reserve
                | VecFunction::ReserveExact
                | VecFunction::TryReserve
                | VecFunction::TryReserveExact
        ) {
            let method = [
                (VecFunction::WithCapacity, VecMethod::WithCapacity),
                (VecFunction::ReserveExact, VecMethod::ReserveExact),
                (VecFunction::TryReserve, VecMethod::TryReserve),
                (VecFunction::TryReserveExact, VecMethod::TryReserveExact),
            ]
            .into_iter()
            .find_map(|(named, method)| (named == function).then_some(method))
            .unwrap_or(VecMethod::Reserve);
            let Some(layout) = self.site_layouts(layouts, span).into_iter().next() else {
                return self.rejected(
                    span,
                    "rydshift: a reservation without the layout of what it holds",
                );
            };
            values.push(layout);
            return self.js.call(
                self.runtime_member(RuntimeValue::Vec, method.as_str()),
                values,
            );
        }
        // `from_elem` is given the element itself.
        let element = if function == VecFunction::FromElem {
            receiver_ty
        } else {
            receiver_ty.and_then(element_of)
        };
        // A mutable borrow of an element that is an object is the object itself.
        let objects = element.is_some_and(|element| !boxed_mutable_reference(element, self.index));
        // A getter gives the places of the elements where the crate reads their addresses.
        let gets_elements = matches!(function, VecFunction::First | VecFunction::Iter)
            || function == VecFunction::IntoIter
                && matches!(receiver_ty, Some(Type::Reference { mutable: false, .. }));
        let mut placed = false;
        if gets_elements
            && let (Some(element), Some(receiver), Some(first)) =
                (element, arguments.first(), values.first_mut())
        {
            let held = std::mem::replace(first, self.js.null());
            *first = match self.laid_out_row(held, receiver, element, span) {
                Ok(laid_out) => {
                    placed = true;
                    laid_out
                }
                Err(held) => held,
            };
        }
        let method = match function {
            // The resolver makes each a call of the impl's record.
            VecFunction::ExtendOne | VecFunction::ExtendReserve => {
                return self.rejected(span, "rydshift: this method dispatches before its impl");
            }
            // A vector's capacity follows `RawVec`'s growth, which the runtime keeps beside it.
            VecFunction::Capacity => VecMethod::Capacity,
            VecFunction::ShrinkToFit => VecMethod::ShrinkToFit,
            VecFunction::ShrinkTo => VecMethod::ShrinkTo,
            VecFunction::SpareCapacityMut => VecMethod::SpareCapacityMut,
            VecFunction::SetLen => VecMethod::SetLen,
            VecFunction::Reserve
            | VecFunction::ReserveExact
            | VecFunction::TryReserve
            | VecFunction::TryReserveExact => {
                return self.rejected(
                    span,
                    "rydshift: a reservation without the layout of what it holds",
                );
            }
            // A vector made of a boxed slice has room for exactly what it holds.
            VecFunction::BoxIntoVec | VecFunction::IntoVec => {
                return match values.into_iter().next() {
                    Some(value) => self.made_vec(value, layouts, span),
                    None => self.rejected(span, "rydshift: Vec wrapper without a value"),
                };
            }
            // What a box held, borrowed for good: an object is its own mutable borrow, and a
            // value borrowed through a place is held in a place of its own nothing else names.
            VecFunction::BoxLeak => {
                let Some(value) = values.into_iter().next() else {
                    return self.rejected(span, "rydshift: Box::leak without a box");
                };
                // A box that is a cell is already the place, and keeps where it lies; the `&mut`
                // of an object is the object, which the cell holds.
                let Some((boxed, Type::Std(StdType::Box, held))) =
                    receiver_ty.map(|boxed| (boxed, boxed))
                else {
                    return value;
                };
                let Some(held) = held.first() else {
                    return value;
                };
                let referenced = boxed_mutable_reference(held, self.index);
                return match (self.celled_box_type(boxed), referenced) {
                    (false, true) => self.js.call(self.runtime(RuntimeValue::CellRef), [value]),
                    (true, false)
                        if !matches!(held, Type::Parameter(_) | Type::Projection { .. }) =>
                    {
                        self.js.member(value, "v")
                    }
                    (true, true | false) | (false, false) => value,
                };
            }
            VecFunction::BoxNew => {
                return match (values.into_iter().next(), arguments.first()) {
                    (Some(value), Some(held)) => self.made_box(value, &held.ty, layouts, span),
                    _ => self.rejected(span, "rydshift: Vec wrapper without a value"),
                };
            }
            VecFunction::AsSlice | VecFunction::IntoBoxedSlice => {
                return match values.into_iter().next() {
                    Some(value) => value,
                    None => self.rejected(span, "rydshift: Vec wrapper without a value"),
                };
            }
            VecFunction::WriteBoxViaMove => {
                return match values.into_iter().nth(1) {
                    Some(value) => value,
                    None => self.rejected(span, "rydshift: Box write without a value"),
                };
            }
            VecFunction::New | VecFunction::BoxNewUninit => VecMethod::New,
            VecFunction::WithCapacity => {
                return self.rejected(
                    span,
                    "rydshift: a reservation without the layout of what it holds",
                );
            }
            // A borrowed vector is iterated in place; an owned one hands its elements over.
            VecFunction::IntoIter => match receiver_ty {
                Some(Type::Reference { mutable: true, .. }) if objects => VecMethod::IterMutObjects,
                Some(Type::Reference { mutable: true, .. }) => VecMethod::IterMut,
                Some(Type::Reference { mutable: false, .. }) if placed => VecMethod::IterMut,
                Some(Type::Reference { mutable: false, .. }) => VecMethod::Iter,
                Some(_) | None => VecMethod::IntoIter,
            },
            VecFunction::Push => VecMethod::Push,
            VecFunction::Len => VecMethod::Len,
            VecFunction::Iter if placed => VecMethod::IterMut,
            VecFunction::Iter => VecMethod::Iter,
            VecFunction::Pop => VecMethod::Pop,
            VecFunction::Clear => VecMethod::Clear,
            VecFunction::First if placed => VecMethod::FirstMut,
            VecFunction::First => VecMethod::First,
            VecFunction::IsEmpty => VecMethod::IsEmpty,
            VecFunction::ToVec => VecMethod::ToVec,
            VecFunction::Insert => VecMethod::Insert,
            VecFunction::Remove => VecMethod::Remove,
            VecFunction::SwapRemove => VecMethod::SwapRemove,
            VecFunction::Dedup => VecMethod::Dedup,
            VecFunction::DedupByKey if objects => VecMethod::DedupByKeyObjects,
            VecFunction::DedupByKey => VecMethod::DedupByKey,
            VecFunction::DedupBy if objects => VecMethod::DedupByObjects,
            VecFunction::DedupBy => VecMethod::DedupBy,
            VecFunction::Retain => VecMethod::Retain,
            VecFunction::RetainMut if objects => VecMethod::RetainMutObjects,
            VecFunction::RetainMut => VecMethod::RetainMut,
            VecFunction::ExtractIf if objects => VecMethod::ExtractIfObjects,
            VecFunction::ExtractIf => VecMethod::ExtractIf,
            VecFunction::Truncate => VecMethod::Truncate,
            VecFunction::Drain => VecMethod::Drain,
            VecFunction::Splice => VecMethod::Splice,
            VecFunction::Extend => VecMethod::Extend,
            VecFunction::ExtendFromSlice => VecMethod::ExtendFromSlice,
            VecFunction::SplitOff => VecMethod::SplitOff,
            VecFunction::FromElem => VecMethod::FromElem,
            VecFunction::Resize => VecMethod::Resize,
            VecFunction::ResizeWith => VecMethod::ResizeWith,
        };
        if matches!(
            function,
            VecFunction::Dedup
                | VecFunction::DedupByKey
                | VecFunction::ExtendFromSlice
                | VecFunction::FromElem
                | VecFunction::Resize
                | VecFunction::ToVec
        ) && let Some(record) = impls
            .first()
            .and_then(|bound| self.trait_record(bound, span))
        {
            values.push(record);
        }
        // The runtime drops the elements a method removes with the glue it is handed.
        if hands_element_glue(function)
            && method != VecMethod::Iter
            && method != VecMethod::IterMut
            && method != VecMethod::IterMutObjects
        {
            let element_glue = element.and_then(|element| self.drop_function(element));
            let key_glue = (function == VecFunction::DedupByKey)
                .then(|| self.key_glue(impls, StdTrait::PartialEq))
                .flatten();
            match key_glue {
                Some(key_glue) => {
                    values.push(element_glue.unwrap_or_else(|| self.js.undefined()));
                    values.push(key_glue);
                }
                None => values.extend(element_glue),
            }
        }
        // What a vector or an array gives up the standard library reads by position where its
        // elements are `Copy`.
        if method == VecMethod::IntoIter
            && let Some(reading) = receiver_ty.and_then(|ty| self.reading(ty))
        {
            if values.len() < 2 {
                values.push(self.js.undefined());
            }
            values.push(self.js.string(reading.as_str()));
        }
        let type_arguments = if function == VecFunction::IntoIter {
            element
                .map(|element| vec![self.compile_type(element)])
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let made = self.js.call_typed(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            type_arguments,
            values,
        );
        // A vector made empty or of what it holds grows by the layout its call hands.
        if matches!(
            function,
            VecFunction::New
                | VecFunction::BoxNewUninit
                | VecFunction::FromElem
                | VecFunction::ToVec
        ) {
            self.made_vec(made, layouts, span)
        } else if placed {
            self.generic_parts(made, element, function == VecFunction::First)
        } else {
            made
        }
    }

    /// `vector`, made by a call that hands the layout of its elements, kept with that layout.
    pub(crate) fn made_vec(
        &self,
        vector: JsExpression<'a>,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        match self.site_layouts(layouts, span).into_iter().next() {
            Some(layout) => self.js.call(
                self.runtime_member(RuntimeValue::Vec, VecMethod::Made.as_str()),
                [vector, layout],
            ),
            None => vector,
        }
    }
}

fn extended_item(ty: &Type) -> Option<Type> {
    ty.iterator_item()
        .cloned()
        .or_else(|| element_of(ty).cloned())
}

fn extend_proof<'proof>(
    proofs: &'proof [Proof],
    extended: &Type,
    item: &Type,
) -> Option<&'proof Proof> {
    proofs.iter().find_map(|proof| {
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend)
            && proof.trait_ref.self_ty == *extended
            && proof.trait_ref.types().next() == Some(item)
        {
            Some(proof)
        } else {
            extend_proof(&proof.nested, extended, item)
        }
    })
}

/// Whether the runtime is handed the drop glue of the elements this function drops.
pub(crate) fn hands_element_glue(function: VecFunction) -> bool {
    match function {
        VecFunction::IntoIter
        | VecFunction::Clear
        | VecFunction::Dedup
        | VecFunction::DedupByKey
        | VecFunction::DedupBy
        | VecFunction::Retain
        | VecFunction::RetainMut
        | VecFunction::Truncate
        | VecFunction::Drain
        | VecFunction::Splice
        | VecFunction::Resize
        | VecFunction::ResizeWith
        // What a clone that panics leaves behind is dropped.
        | VecFunction::ToVec
        | VecFunction::FromElem => true,
        // What it takes out is the caller's, and what it leaves stays.
        VecFunction::ExtractIf
        | VecFunction::New
        | VecFunction::WithCapacity
        | VecFunction::BoxIntoVec
        | VecFunction::Push
        | VecFunction::WriteBoxViaMove
        | VecFunction::BoxNewUninit
        | VecFunction::BoxNew
        | VecFunction::BoxLeak
        | VecFunction::Len
        | VecFunction::Iter
        | VecFunction::Pop
        | VecFunction::First
        | VecFunction::IsEmpty
        | VecFunction::AsSlice
        | VecFunction::IntoBoxedSlice
        | VecFunction::IntoVec
        | VecFunction::Insert
        | VecFunction::Remove
        | VecFunction::SwapRemove
        | VecFunction::Extend
        | VecFunction::ExtendOne
        | VecFunction::ExtendReserve
        | VecFunction::ExtendFromSlice
        | VecFunction::SplitOff
        | VecFunction::Capacity
        | VecFunction::Reserve
        | VecFunction::ReserveExact
        | VecFunction::TryReserve
        | VecFunction::TryReserveExact
        | VecFunction::ShrinkToFit
        | VecFunction::ShrinkTo
        | VecFunction::SpareCapacityMut
        | VecFunction::SetLen => false,
    }
}
