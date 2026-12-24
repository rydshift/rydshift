//! Coercions whose runtime representation changes.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::coercion::{CoercionKind, ObjectCopy};
use rydshift_ir::expression::Expression;
use rydshift_ir::expression::ExpressionKind;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::records::supertraits::declared;
use super::super::host::worker::spawned;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{ClosureMethod, DynDrop, DynField, DynMade};
use super::super::runtime::vec::VecMethod;

pub(crate) mod copies;
mod text_errors;
mod unsized_value;

/// What a value is made a trait object of: the trait, the impl's proof, the value's layout, the
/// value where the object owns it, and what a worker's message copies it by, where it can.
#[derive(Clone, Copy)]
pub(crate) struct MadeObject<'p> {
    pub(crate) trait_id: TraitId,
    pub(crate) proof: &'p Proof,
    pub(crate) layout: Option<LayoutSite>,
    pub(crate) owned: Option<&'p Type>,
    pub(crate) copy: Option<&'p ObjectCopy>,
    /// What the object is made of a `&mut` of, where it is.
    pub(crate) lent: Option<&'p Type>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Adds to `keyed` the record of every supertrait of `from` that `proof`, a proof of it,
    /// proves, inherited ones included, once by each name the vtable of an object of `principal`,
    /// or of a trait of the standard library's, holds it by.
    fn object_supertrait_records(
        &self,
        principal: Option<&Trait>,
        (from, proof): (&TraitRef, &Proof),
        span: SpanId,
        keyed: &mut Vec<(String, JsExpression<'a>)>,
    ) -> Option<()> {
        for (index, supertrait) in proof.supertraits.iter().enumerate() {
            let trait_id = supertrait.trait_ref.trait_id;
            // A supertrait whose methods take the value by value is never called through the
            // object, whose vtable holds no record of it (`vtables/never_called.rs`).
            if let TraitId::Std(held) = trait_id
                && held.object_only_holds()
            {
                continue;
            }
            let Some(declared) = self.proved_supertrait(from, index, trait_id) else {
                self.error(
                    span,
                    "rydshift: a proof of a supertrait its trait does not have",
                );
                return None;
            };
            let name = match principal {
                Some(principal) => self.vtable_member_of(principal, &declared, span)?,
                None => self.vtable_member(trait_id, span)?,
            };
            if !keyed.iter().any(|(known, _)| *known == name) {
                let record = self.trait_record(supertrait, span)?;
                keyed.push((name, self.placed_record(supertrait, record)));
            }
            self.object_supertrait_records(principal, (&declared, supertrait), span, keyed)?;
        }
        Some(())
    }

    /// `record`, of what `proof` proves, as an object's vtable holds it: one of an iterator trait
    /// of a value its object reaches through a place takes that place.
    fn placed_record(&self, proof: &Proof, record: JsExpression<'a>) -> JsExpression<'a> {
        if !self.reference_is_boxed(&proof.trait_ref.self_ty) {
            return record;
        }
        self.record_through_place(&proof.trait_ref.self_ty, proof.trait_ref.trait_id, record)
    }

    /// `operand` coerced by `kind` to the type of `expression`.
    pub(super) fn coerced(
        &self,
        kind: &CoercionKind,
        operand: &Expression,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if let CoercionKind::ReferencePointer { within } = kind {
            return self.reference_pointer(operand, *within, expression.span);
        }
        let value = self.compile_expr(operand);
        // An array made a slice, whose elements start where the array does, where that is read.
        if let (
            CoercionKind::Unsize,
            Type::Reference { pointee: array, .. },
            Type::Reference { pointee: slice, .. },
        ) = (kind, &operand.ty, &expression.ty)
            && let (Type::Array { element, .. }, Type::Slice(_)) = (array.as_ref(), slice.as_ref())
            && self.places_item(element)
        {
            return if self.addressed.own().holds(slice) {
                self.array_made_slice(value, operand)
            } else {
                self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "slicedArray"),
                    [value],
                )
            };
        }
        let (value, lying) = self.unsized_cell(value, kind, (&operand.ty, &expression.ty));
        if let CoercionKind::FunctionTraitObject { trait_id, vtable } = kind {
            return self.callable_with_vtable(
                (value, &expression.ty),
                *trait_id,
                *vtable,
                expression.span,
            );
        }
        if let CoercionKind::TraitObject {
            trait_id,
            proof,
            layout,
            owned,
            copy,
        } = kind
        {
            let lent = match &operand.ty {
                Type::Reference {
                    mutable: true,
                    pointee,
                } => Some(pointee.as_ref()),
                _ => None,
            };
            let made = MadeObject {
                trait_id: *trait_id,
                proof,
                layout: Some(*layout),
                owned: owned.as_ref(),
                copy: copy.as_deref(),
                lent,
            };
            let types = (&operand.ty, &expression.ty);
            if !self.unsizes_itself(types.0, types.1) {
                return self.object_within(value, made, types, expression.span);
            }
            let made = self.trait_object(value, made, expression.span);
            if let Some(lying) = lying {
                return js.call(
                    self.runtime_member(RuntimeValue::Ptr, "dynPlaced"),
                    [made, lying],
                );
            }
            return self.placed_object(made, operand, &expression.ty, expression.span);
        }
        if let CoercionKind::Relocated(storage) = kind {
            return self.relocated(value, storage, expression.span);
        }
        if let CoercionKind::Wrapping { levels, elements } = kind {
            return self.wrapping_pointer(
                value,
                (levels.as_slice(), *elements),
                (&operand.ty, &expression.ty),
                expression.span,
            );
        }
        if let CoercionKind::PointerReference { check } = kind {
            return self.pointer_referenced(
                value,
                check.as_ref(),
                (&operand.ty, &expression.ty),
                expression.span,
            );
        }
        if let CoercionKind::IntoIterator { proof, extensions } = kind {
            return self
                .iterated_value(value, proof, extensions, expression.span)
                .unwrap_or_else(|| self.js.undefined());
        }
        // The runtime hands it the line of each of the library's calls. A callable of a type
        // parameter is marked already where it tracks its caller, as the runtime tells.
        if let CoercionKind::Tracking = kind {
            if matches!(operand.ty, Type::Parameter(_)) {
                return value;
            }
            return js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::Tracking.as_str()),
                [value],
            );
        }
        // One that tracks its caller is handed the line the library calls it from.
        if let CoercionKind::Located {
            caller,
            trait_caller,
        } = kind
        {
            let (Some(caller), Some(trait_caller)) = (
                self.caller_location(*caller, expression.span),
                self.caller_location(*trait_caller, expression.span),
            ) else {
                return value;
            };
            return js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::Located.as_str()),
                [value, caller, trait_caller],
            );
        }
        if let CoercionKind::RangeBounds { proof } = kind {
            let held = self.consumed_range(value, &operand.ty);
            return self.range_of_bounds(held, proof, expression.span);
        }
        if let CoercionKind::TraitObjectUpcast { proof } = kind {
            return self.trait_object_upcast(
                value,
                (&operand.ty, &expression.ty),
                proof,
                expression.span,
            );
        }
        // A function a worker can run is registered with the module written for its worker.
        if let CoercionKind::ReifyFunctionPointer { worker }
        | CoercionKind::ClosureFunctionPointer { worker } = kind
            && let Some(spawned) = spawned(operand, &expression.ty, worker.as_deref())
        {
            return match (spawned, worker.as_deref()) {
                (Ok(spawned), Some(worker)) => {
                    self.worker_entry(&spawned, worker, (value, &expression.ty), expression.span)
                }
                (Ok(_), None) | (Err(()), _) => self.rejected(
                    expression.span,
                    "rydshift: a worker's module is written of the function it runs where it becomes a function value, and this is an instance the type parameters around it choose",
                ),
            };
        }
        // A closure made a function pointer in code of no type parameters is the module's
        // constant, which it registers, so that a worker's message can name it, and so is a
        // standard function or a constructor made one, which is written as a function of its own.
        // Only a closure written here is made here; one a local holds was made where it is written.
        if matches!(
            kind,
            CoercionKind::ClosureFunctionPointer { .. } | CoercionKind::ReifyFunctionPointer { .. }
        ) && matches!(
            operand.kind,
            ExpressionKind::Closure { .. } | ExpressionKind::Constructor { .. }
        ) {
            if self.makes_one_value(operand.span) {
                return self.hoisted_pointer(value, &expression.ty, expression.span);
            }
            // In generic code, the one registered for the instance it runs as.
            if let Some(values) = self.value_instances_here() {
                return self.instance_value(values, expression.span, &expression.ty, || value);
            }
        }
        if matches!(
            (&operand.ty, &expression.ty),
            (
                Type::Reference { mutable: true, pointee: source },
                Type::Reference { mutable: true, pointee: target }
            ) if matches!(source.peel_references(), Type::Std(StdType::Vec, _) | Type::Array { .. })
                && matches!(target.peel_references(), Type::Slice(_))
        ) {
            let name = self.spill("slice", value, &operand.ty);
            let array = js.ident(&name);
            let length = js.call(
                self.runtime_member(RuntimeValue::Vec, VecMethod::Len.as_str()),
                [js.ident(&name)],
            );
            js.call(
                self.runtime_member(RuntimeValue::Vec, VecMethod::SliceMut.as_str()),
                [array, js.number(0.0), length],
            )
        } else {
            value
        }
    }

    /// `data` made the trait object `made` says.
    pub(crate) fn trait_object(
        &self,
        data: JsExpression<'a>,
        made: MadeObject<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let lent = made.lent;
        let Some((layout, vtable)) = self.object_parts(&made, span) else {
            return self.js.undefined();
        };
        // A `&mut` of a value a `Ref` reaches is that `Ref`: the object reads and writes its
        // value through it.
        if lent.is_some_and(|pointee| self.reference_is_boxed(pointee)) {
            return self.js.call(
                self.runtime_member(RuntimeValue::Dyn, DynMade::Lent.as_str()),
                [data, layout, vtable],
            );
        }
        self.js.object([
            (DynField::Data.as_str().to_string(), data),
            (DynField::Layout.as_str().to_string(), layout),
            (DynField::Vtable.as_str().to_string(), vtable),
        ])
    }

    /// The layout and the vtable of the object `made` says.
    fn object_parts(
        &self,
        made: &MadeObject<'_>,
        span: SpanId,
    ) -> Option<(JsExpression<'a>, JsExpression<'a>)> {
        let key = made.copy.map(|copy| self.object_copy_key(made, copy, span));
        let layout = self
            .site_layouts(made.layout, span)
            .into_iter()
            .next()
            .unwrap_or_else(|| self.js.undefined());
        let vtable =
            self.object_vtable(made.trait_id, made.proof, made.owned, key.as_deref(), span)?;
        Some((layout, vtable))
    }

    /// `value`, a pointer of type `source` to what holds the value `made` says is made an object,
    /// as one of type `target`, which holds that object.
    fn object_within(
        &self,
        value: JsExpression<'a>,
        made: MadeObject<'_>,
        (source, target): (&Type, &Type),
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some((layout, vtable)) = self.object_parts(&made, span) else {
            return self.js.undefined();
        };
        let pair = self.spill_inferred(
            "pair",
            self.js.object([
                (DynField::Layout.as_str().to_string(), layout),
                (DynField::Vtable.as_str().to_string(), vtable),
            ]),
        );
        self.unsized_pointer(
            value,
            (source, target),
            &|held, source| self.held_object(held, source, &pair),
            span,
        )
    }

    /// The vtable of an object of `trait_id` of a value `proof` proves implements it: the
    /// trait's record and its supertraits', the glue of the value it owns, where it owns one,
    /// and `key`, where a worker's message can copy it.
    pub(super) fn object_vtable(
        &self,
        trait_id: TraitId,
        proof: &Proof,
        owned: Option<&Type>,
        key: Option<&str>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // A trait object that owns its value carries the glue that drops it.
        let glue = owned
            .and_then(|owned| self.drop_function(owned))
            .map(|glue| {
                (
                    self.runtime_member(RuntimeValue::Dyn, DynDrop::Glue.as_str()),
                    glue,
                )
            });
        let copied = key.map(|key| {
            (
                self.runtime_member(RuntimeValue::Dyn, DynDrop::CopyKey.as_str()),
                self.js.string(key),
            )
        });
        // A method that takes a value a `&mut` reaches through a `Ref` by `&mut` is handed a
        // place of the object's data.
        let placed = self.reference_is_boxed(&proof.trait_ref.self_ty).then(|| {
            (
                self.runtime_member(RuntimeValue::Dyn, DynDrop::Placed.as_str()),
                self.js.bool(true),
            )
        });
        // An object no call reaches into has no record: its vtable holds the drop glue.
        if let TraitId::Std(held) = trait_id
            && held.object_only_holds()
        {
            return Some(self.js.object_with_computed(
                None,
                Vec::new(),
                glue.into_iter().chain(copied),
            ));
        }
        let record = self.trait_record(proof, span)?;
        let record = self.placed_record(proof, record);
        let record_name = self.temp("vt");
        self.push(self.js.let_decl(&record_name, None, Some(record), true));
        let principal = self.index.user_trait(trait_id);
        let from = principal.map_or_else(|| proof.trait_ref.clone(), declared);
        let own = match principal {
            Some(principal) => self.vtable_member_of(principal, &from, span)?,
            None => self.vtable_member(trait_id, span)?,
        };
        let mut keyed = vec![(own, self.js.ident(&record_name))];
        self.object_supertrait_records(principal, (&from, proof), span, &mut keyed)?;
        Some(self.js.object_with_computed(
            Some(self.js.ident(&record_name)),
            keyed,
            glue.into_iter().chain(copied).chain(placed),
        ))
    }

    /// `value`, of type `source`, a pointer to an object or to what holds one, as one of type
    /// `target`, whose object is of the supertrait `proof` proves through the vtable.
    pub(super) fn trait_object_upcast(
        &self,
        value: JsExpression<'a>,
        (source, target): (&Type, &Type),
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        if self.unsizes_itself(source, target) {
            let object = self.spill_inferred("dyn", value);
            return self.upcast_object(&|| self.js.ident(&object), proof, span);
        }
        self.unsized_pointer(
            value,
            (source, target),
            &|held, _| self.upcast_object(held.read, proof, span),
            span,
        )
    }

    /// The object `object` reads, as one of the supertrait `proof` proves through its vtable.
    fn upcast_object(
        &self,
        object: &dyn Fn() -> JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        let ProofSource::Vtable { supertraits, .. } = &proof.source else {
            return self.rejected(span, "rydshift: trait-object upcast lacks vtable proof");
        };
        let Type::TraitObject(source) = proof.trait_ref.self_ty.peel_references() else {
            return self.rejected(span, "rydshift: trait-object upcast of no trait object");
        };
        // An object of a trait of functions made of one whose trait extends it is the function,
        // called through a vtable the source's holds.
        if let TraitId::Std(callable @ (StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)) =
            proof.trait_ref.trait_id
        {
            return self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "callableUpcast"),
                [
                    self.object_function(object()),
                    self.js.member(object(), DynField::Vtable.as_str()),
                    self.js.string(&format!("{callable:?}")),
                ],
            );
        }
        let vtable = || self.js.member(object(), DynField::Vtable.as_str());
        let mut spreads = vec![vtable()];
        // An object of a trait whose methods take the value by value holds no record, only the
        // glue its source's vtable holds.
        let holds =
            matches!(proof.trait_ref.trait_id, TraitId::Std(held) if held.object_only_holds());
        if !holds {
            let Some((reached, target)) = self.vtable_step(source.trait_id, supertraits, span)
            else {
                return self.js.undefined();
            };
            spreads.push(self.js.member(vtable(), &target));
            let Some(renamed) = self.upcast_members(source.trait_id, &reached, span) else {
                return self.js.undefined();
            };
            if !renamed.is_empty() {
                let members: Vec<_> = renamed
                    .into_iter()
                    .map(|(name, held)| (name, self.js.member(vtable(), &held)))
                    .collect();
                spreads.push(self.js.object(members));
            }
        }
        // The upcast's data is the source's, which a method that takes it by `&mut` writes.
        self.js.call(
            self.runtime_member(RuntimeValue::Dyn, DynMade::Viewed.as_str()),
            [object(), self.js.object_of_spreads(spreads)],
        )
    }
}
