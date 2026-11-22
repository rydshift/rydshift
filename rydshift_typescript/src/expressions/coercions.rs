//! Coercions whose runtime representation changes.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::coercion::{CoercionKind, ObjectCopy};
use rydshift_ir::expression::Expression;
use rydshift_ir::expression::ExpressionKind;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::host::functions::plain_function;
use super::super::host::worker::spawned;
use super::super::js::Param as JsParam;
use super::super::runtime::dynamic::{DynDrop, DynField, DynMade};
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::vec::VecMethod;
use super::super::runtime::{RuntimeType, RuntimeValue};

pub(crate) mod copies;

/// What a value is made a trait object of: the trait, the impl's proof, the value's layout, the
/// value where the object owns it, and what a worker's message copies it by, where it can.
#[derive(Clone, Copy)]
pub(crate) struct MadeObject<'p> {
    pub(crate) trait_id: TraitId,
    pub(crate) proof: &'p Proof,
    pub(crate) layout: Option<LayoutSite>,
    pub(crate) owned: Option<&'p Type>,
    pub(crate) copy: Option<&'p ObjectCopy>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Adds every runtime supertrait record of `proof`, including inherited ones, once.
    fn object_supertrait_records(
        &self,
        proof: &Proof,
        span: SpanId,
        borrowed_iterator: bool,
        seen: &mut Vec<TraitId>,
        keyed: &mut Vec<(String, JsExpression<'a>)>,
    ) -> Option<()> {
        for supertrait in &proof.supertraits {
            let trait_id = supertrait.trait_ref.trait_id;
            // A supertrait whose methods take the value by value is never called through the
            // object, whose vtable holds no record of it (`vtables/never_called.rs`).
            if let TraitId::Std(held) = trait_id
                && held.object_only_holds()
            {
                continue;
            }
            if !seen.contains(&trait_id) {
                seen.push(trait_id);
                let record = self.trait_record(supertrait, span)?;
                let record = self.through_place(proof, supertrait, record);
                keyed.push((
                    self.vtable_member(trait_id, span)?,
                    self.borrowed_iterator_record(record, trait_id, borrowed_iterator),
                ));
            }
            self.object_supertrait_records(supertrait, span, borrowed_iterator, seen, keyed)?;
        }
        Some(())
    }

    /// `record`, of the supertrait `supertrait` of the object `proof` proves: where the object's
    /// trait takes its value by `&mut` and the value is one a mutable borrow holds as a reference
    /// object, the object holds that place, and the record of `Deref`, `Index` or `Borrow`, which
    /// takes the value by `&self`, reads the value out of it.
    fn through_place(
        &self,
        proof: &Proof,
        supertrait: &Proof,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let pair = (proof.trait_ref.trait_id, supertrait.trait_ref.trait_id);
        let member = if pair
            == (
                TraitId::Std(StdTrait::DerefMut),
                TraitId::Std(StdTrait::Deref),
            ) {
            "deref"
        } else if pair
            == (
                TraitId::Std(StdTrait::IndexMut),
                TraitId::Std(StdTrait::Index),
            )
        {
            "index"
        } else if pair
            == (
                TraitId::Std(StdTrait::View(ViewTrait::BorrowMut)),
                TraitId::Std(StdTrait::View(ViewTrait::Borrow)),
            )
        {
            "borrow"
        } else {
            return record;
        };
        let held = &proof.trait_ref.self_ty;
        if !self.reference_is_boxed(held) {
            return record;
        }
        let name = self.temp("vt");
        self.push(js.let_decl(&name, None, Some(record), true));
        let place = self.temp("place");
        let index = self.temp("index");
        let mut params = vec![JsParam {
            name: place.clone(),
            ty: Some(
                self.runtime_type_with_arguments(RuntimeType::Ref, vec![self.compile_type(held)]),
            ),
            optional: false,
        }];
        let mut values = vec![js.member(js.ident(&place), ReferenceField::Value.as_str())];
        if member == "index" {
            let indexed = supertrait
                .trait_ref
                .arguments
                .first()
                .map(|argument| self.compile_type(argument));
            params.push(JsParam {
                name: index.clone(),
                ty: indexed,
                optional: false,
            });
            values.push(js.ident(&index));
        }
        js.object([(
            member.to_owned(),
            js.arrow_expr(params, js.call(js.member(js.ident(&name), member), values)),
        )])
    }

    /// `operand` coerced by `kind` to the type of `expression`.
    pub(super) fn coerced(
        &self,
        kind: &CoercionKind,
        operand: &Expression,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let value = self.compile_expr(operand);
        if let CoercionKind::TraitObject {
            trait_id,
            proof,
            layout,
            owned,
            copy,
        } = kind
        {
            return self.trait_object(
                value,
                MadeObject {
                    trait_id: *trait_id,
                    proof,
                    layout: Some(*layout),
                    owned: owned.as_ref(),
                    copy: copy.as_deref(),
                },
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
            if self
                .item
                .get()
                .is_some_and(|item| plain_function(self.index, item))
            {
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
        } = made;
        let key = copy.map(|copy| self.object_copy_key(&made, copy, span));
        let layout = self
            .site_layouts(layout, span)
            .into_iter()
            .next()
            .unwrap_or_else(|| self.js.undefined());
        // Each method of `fmt::Write` takes its writer by `&mut`: an object that owns a value
        // whose `&mut` is a holder of it holds the value in one.
        let data = if trait_id == TraitId::Std(StdTrait::FmtWrite)
            && owned.is_some_and(|owned| self.reference_is_boxed(owned))
        {
            self.js.call(self.runtime(RuntimeValue::CellRef), [data])
        } else {
            data
        };
        let Some(vtable) = self.object_vtable(trait_id, proof, owned, key.as_deref(), span) else {
            return self.js.undefined();
        };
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
        let mut keyed = vec![(
            self.vtable_member(trait_id, span)?,
            self.js.ident(&record_name),
        )];
        let mut seen = vec![trait_id];
        self.object_supertrait_records(proof, span, borrowed_iterator, &mut seen, &mut keyed)?;
        Some(self.js.object_with_computed(
            Some(self.js.ident(&record_name)),
            keyed,
            glue.into_iter().chain(copied),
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

    /// `Box<dyn Error>` made from text, as the runtime makes it, keeping the layout of the
    /// `String` the standard library's error of text holds, which `layout` hands.
    pub(crate) fn text_error(
        &self,
        text: JsExpression<'a>,
        layout: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(layout) = self.site_layouts(layout, span).into_iter().next() else {
            return self.rejected(
                span,
                "rydshift: a `Box<dyn Error>` of text without the layout of what it holds",
            );
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Dyn, DynMade::TextError.as_str()),
            [text, layout],
        )
    }

    pub(super) fn trait_object_upcast(
        &self,
        value: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !matches!(proof.source, ProofSource::Vtable { .. }) {
            return self.rejected(span, "rydshift: trait-object upcast lacks vtable proof");
        }
        // An object of a trait whose methods take the value by value holds no record, only the
        // glue its source's vtable holds.
        let holds =
            matches!(proof.trait_ref.trait_id, TraitId::Std(held) if held.object_only_holds());
        let target = if holds {
            None
        } else {
            let Some(target) = self.vtable_member(proof.trait_ref.trait_id, span) else {
                return self.js.undefined();
            };
            Some(target)
        };
        let object_name = self.temp("dyn");
        self.push(self.js.let_decl(&object_name, None, Some(value), true));
        let source_vtable = self
            .js
            .member(self.js.ident(&object_name), DynField::Vtable.as_str());
        let target_record = target.map(|target| {
            self.js.member(
                self.js
                    .member(self.js.ident(&object_name), DynField::Vtable.as_str()),
                &target,
            )
        });
        self.js.object([
            (
                DynField::Data.as_str().to_string(),
                self.js
                    .member(self.js.ident(&object_name), DynField::Data.as_str()),
            ),
            (
                DynField::Layout.as_str().to_string(),
                self.js
                    .member(self.js.ident(&object_name), DynField::Layout.as_str()),
            ),
            (
                DynField::Vtable.as_str().to_string(),
                self.js.object_of_spreads(
                    std::iter::once(source_vtable)
                        .chain(target_record)
                        .collect(),
                ),
            ),
        ])
    }
}

/// Whether an iterator trait object in `ty` is held in a `RefCell`. Calls on the object then
/// carry a `RefMut` as their data while the borrow lives.
fn iterator_behind_cell(ty: &Type) -> bool {
    fn iterator_object(ty: &Type) -> bool {
        match ty {
            Type::TraitObject(object) => object.iterator_item().is_some(),
            Type::Reference { pointee, .. } => iterator_object(pointee),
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
        Type::Reference { pointee, .. } => iterator_behind_cell(pointee),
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
