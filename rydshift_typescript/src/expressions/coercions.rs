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
use super::super::runtime::dynamic::{DynDrop, DynField, DynMade};
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::vec::VecMethod;

pub(crate) mod copies;
mod text_errors;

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
        borrowed_iterator: bool,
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
                keyed.push((
                    name,
                    self.borrowed_iterator_record(record, trait_id, borrowed_iterator),
                ));
            }
            self.object_supertrait_records(
                principal,
                (&declared, supertrait),
                span,
                borrowed_iterator,
                keyed,
            )?;
        }
        Some(())
    }

    /// `operand` coerced by `kind` to the type of `expression`.
    pub(super) fn coerced(
        &self,
        kind: &CoercionKind,
        operand: &Expression,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if let CoercionKind::ReferencePointer { replaced, within } = kind {
            return self.reference_pointer(operand, (*replaced, *within), expression.span);
        }
        let value = self.compile_expr(operand);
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
            let made = self.trait_object(
                value,
                MadeObject {
                    trait_id: *trait_id,
                    proof,
                    layout: Some(*layout),
                    owned: owned.as_ref(),
                    copy: copy.as_deref(),
                    lent,
                },
                expression.span,
            );
            return self.placed_object(made, operand, &expression.ty, expression.span);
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
        if let CoercionKind::RangeBounds { proof } = kind {
            let held = self.consumed_range(value, &operand.ty);
            return self.range_of_bounds(held, proof, expression.span);
        }
        if let CoercionKind::TraitObjectUpcast { proof } = kind {
            // An object whose trait has a function supertrait is the function it holds.
            if matches!(expression.ty.peel_references(), Type::Function { .. })
                || matches!(&expression.ty, Type::Std(StdType::Box, held)
                    if matches!(held.first(), Some(Type::Function { .. })))
            {
                return self.object_function(value);
            }
            return self.trait_object_upcast(value, proof, expression.span);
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
        let MadeObject {
            trait_id,
            proof,
            layout,
            owned,
            copy,
            lent,
        } = made;
        let key = copy.map(|copy| self.object_copy_key(&made, copy, span));
        let layout = self
            .site_layouts(layout, span)
            .into_iter()
            .next()
            .unwrap_or_else(|| self.js.undefined());
        let Some(vtable) = self.object_vtable(trait_id, proof, owned, key.as_deref(), span) else {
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
        let borrowed_iterator = iterator_behind_cell(&proof.trait_ref.self_ty);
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
        let record = self.borrowed_iterator_record(record, trait_id, borrowed_iterator);
        let record_name = self.temp("vt");
        self.push(self.js.let_decl(&record_name, None, Some(record), true));
        let principal = self.index.user_trait(trait_id);
        let from = principal.map_or_else(|| proof.trait_ref.clone(), declared);
        let own = match principal {
            Some(principal) => self.vtable_member_of(principal, &from, span)?,
            None => self.vtable_member(trait_id, span)?,
        };
        let mut keyed = vec![(own, self.js.ident(&record_name))];
        self.object_supertrait_records(
            principal,
            (&from, proof),
            span,
            borrowed_iterator,
            &mut keyed,
        )?;
        Some(self.js.object_with_computed(
            Some(self.js.ident(&record_name)),
            keyed,
            glue.into_iter().chain(copied).chain(placed),
        ))
    }

    /// An iterator record whose receiver is the `RefMut` that guards its concrete iterator.
    fn borrowed_iterator_record(
        &self,
        record: JsExpression<'a>,
        trait_id: TraitId,
        borrowed: bool,
    ) -> JsExpression<'a> {
        if !borrowed {
            return record;
        }
        let method = match trait_id {
            TraitId::Std(StdTrait::Iterator) => Some(IteratorMethod::BorrowedRecord),
            TraitId::Std(StdTrait::DoubleEndedIterator) => {
                Some(IteratorMethod::BorrowedDoubleEndedRecord)
            }
            TraitId::Std(StdTrait::ExactSizeIterator) => {
                Some(IteratorMethod::BorrowedExactSizeRecord)
            }
            TraitId::Std(_) | TraitId::User(_) => None,
        };
        match method {
            Some(method) => self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                [record],
            ),
            None => record,
        }
    }

    pub(super) fn trait_object_upcast(
        &self,
        value: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        let ProofSource::Vtable { supertraits, .. } = &proof.source else {
            return self.rejected(span, "rydshift: trait-object upcast lacks vtable proof");
        };
        let Type::TraitObject(source) = proof.trait_ref.self_ty.peel_references() else {
            return self.rejected(span, "rydshift: trait-object upcast of no trait object");
        };
        let object_name = self.temp("dyn");
        self.push(self.js.let_decl(&object_name, None, Some(value), true));
        let vtable = || {
            self.js
                .member(self.js.ident(&object_name), DynField::Vtable.as_str())
        };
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
            [
                self.js.ident(&object_name),
                self.js.object_of_spreads(spreads),
            ],
        )
    }
}

/// Whether an iterator trait object in `ty` is held in a `RefCell`. Calls on the object then
/// carry a `RefMut` as their data while the borrow lives.
fn iterator_behind_cell(ty: &Type) -> bool {
    fn iterator_object(ty: &Type) -> bool {
        match ty {
            Type::TraitObject(object) => object.iterator_item().is_some(),
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                iterator_object(pointee)
            }
            Type::Std(_, held) => held.first().is_some_and(iterator_object),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Host(_) => false,
        }
    }

    match ty {
        Type::Std(StdType::RefCell, held) => held.first().is_some_and(iterator_object),
        Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
            iterator_behind_cell(pointee)
        }
        Type::Std(StdType::Box | StdType::Pin | StdType::Rc | StdType::Weak, held) => {
            held.first().is_some_and(iterator_behind_cell)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => false,
    }
}
