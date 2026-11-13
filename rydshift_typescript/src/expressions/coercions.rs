//! Coercions whose runtime representation changes.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::coercion::{CoercionKind, ObjectCopy};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::host::worker::spawned;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{DynDrop, DynField};
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::super::runtime::vec::VecMethod;

mod copies;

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
            if !seen.contains(&trait_id) {
                seen.push(trait_id);
                let record = self.trait_record(supertrait, span)?;
                keyed.push((
                    self.vtable_member(trait_id, span)?,
                    self.borrowed_iterator_record(record, trait_id, borrowed_iterator),
                ));
            }
            self.object_supertrait_records(supertrait, span, borrowed_iterator, seen, keyed)?;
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
            return self.trait_object_upcast(value, proof, expression.span);
        }
        // A function a worker can run is registered with the module written for its worker.
        if let CoercionKind::ReifyFunctionPointer { worker }
        | CoercionKind::ClosureFunctionPointer { worker } = kind
            && let Some(spawned) = spawned(operand, &expression.ty, worker.as_deref())
        {
            return match (spawned, worker.as_deref()) {
                (Ok(spawned), Some(worker)) => {
                    self.worker_entry(&spawned, worker, value, expression.span)
                }
                (Ok(_), None) | (Err(()), _) => self.rejected(
                    expression.span,
                    "rydshift: a worker's module is written of the function it runs where it becomes a function value, and this is an instance the type parameters around it choose",
                ),
            };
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

    /// `Box<dyn Error>` made from text. The standard library wraps it in a private error whose
    /// `Display` and `Debug` are the text's and which has no source.
    pub(crate) fn text_error(&self, text: JsExpression<'a>) -> JsExpression<'a> {
        let js = &self.js;
        let record = |member: TraitRecordMember| {
            (
                member.as_str().to_string(),
                self.runtime_member(RuntimeValue::Str, member.as_str()),
            )
        };
        // An error made of text has no source.
        let sourceless = || {
            js.arrow_expr(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(js.ty_string()),
                    optional: false,
                }],
                js.null(),
            )
        };
        let vtable = js.object([
            (TraitMethod::Source.as_str().to_string(), sourceless()),
            (
                TraitRecordMember::Error.as_str().to_string(),
                js.object([(TraitMethod::Source.as_str().to_string(), sourceless())]),
            ),
            record(TraitRecordMember::Debug),
            record(TraitRecordMember::Display),
        ]);
        js.object([
            (DynField::Data.as_str().to_string(), text),
            (DynField::Layout.as_str().to_string(), self.js.undefined()),
            (DynField::Vtable.as_str().to_string(), vtable),
        ])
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
        let Some(target) = self.vtable_member(proof.trait_ref.trait_id, span) else {
            return self.js.undefined();
        };
        let object_name = self.temp("dyn");
        self.push(self.js.let_decl(&object_name, None, Some(value), true));
        let source_vtable = self
            .js
            .member(self.js.ident(&object_name), DynField::Vtable.as_str());
        let target_record = self.js.member(
            self.js
                .member(self.js.ident(&object_name), DynField::Vtable.as_str()),
            &target,
        );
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
                self.js
                    .object_of_spreads(vec![source_vtable, target_record]),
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
