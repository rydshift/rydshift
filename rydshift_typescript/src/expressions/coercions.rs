//! Coercions whose runtime representation changes.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{DynDrop, DynField};
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::runtime::records::RecordParameter;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn trait_object(
        &self,
        data: JsExpression<'a>,
        trait_id: TraitId,
        proof: &Proof,
        layout: Option<LayoutSite>,
        owned: Option<&Type>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let layout = self
            .site_layouts(layout, span)
            .into_iter()
            .next()
            .unwrap_or_else(|| self.js.undefined());
        if matches!(
            trait_id,
            TraitId::Std(
                StdTrait::Iterator | StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator
            )
        ) {
            return self.iterator_object(data, proof, owned, span);
        }
        // An object of auto traits alone has no record: its vtable holds the drop glue.
        if let TraitId::Std(marker) = trait_id
            && marker.is_marker()
        {
            let glue = owned
                .and_then(|owned| self.drop_function(owned))
                .map(|glue| {
                    (
                        self.runtime_member(RuntimeValue::Dyn, DynDrop::Glue.as_str()),
                        glue,
                    )
                });
            return self.js.object([
                (DynField::Data.as_str().to_string(), data),
                (DynField::Layout.as_str().to_string(), layout),
                (
                    DynField::Vtable.as_str().to_string(),
                    self.js.object_with_computed(None, Vec::new(), glue),
                ),
            ]);
        }
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let record_name = self.temp("vt");
        self.push(self.js.let_decl(&record_name, None, Some(record), true));
        let mut keyed = Vec::new();
        let Some(principal) = self.vtable_member(trait_id, span) else {
            return self.js.undefined();
        };
        keyed.push((principal, self.js.ident(&record_name)));
        for supertrait in &proof.supertraits {
            let Some(name) = self.vtable_member(supertrait.trait_ref.trait_id, span) else {
                return self.js.undefined();
            };
            let Some(record) = self.trait_record(supertrait, span) else {
                return self.js.undefined();
            };
            keyed.push((name, record));
        }
        // A trait object that owns its value carries the glue that drops it.
        let glue = owned
            .and_then(|owned| self.drop_function(owned))
            .map(|glue| {
                (
                    self.runtime_member(RuntimeValue::Dyn, DynDrop::Glue.as_str()),
                    glue,
                )
            });
        let vtable = self
            .js
            .object_with_computed(Some(self.js.ident(&record_name)), keyed, glue);
        self.js.object([
            (DynField::Data.as_str().to_string(), data),
            (DynField::Layout.as_str().to_string(), layout),
            (DynField::Vtable.as_str().to_string(), vtable),
        ])
    }

    /// An object of an iterator trait: the runtime's iterator. One of the runtime's is itself;
    /// any other is wrapped by its record, with the records of what else the object steps it
    /// by, and dropped by the object where the object owns it.
    fn iterator_object(
        &self,
        iterator: JsExpression<'a>,
        proof: &Proof,
        owned: Option<&Type>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let concrete = proof.trait_ref.self_ty.peel_references();
        if !matches!(
            concrete,
            Type::Adt(..) | Type::Parameter(_) | Type::Projection { .. }
        ) {
            return iterator;
        }
        // The record of `Iterator` is the proof's own, or the supertrait's beside it.
        let stepped = std::iter::once(proof)
            .chain(&proof.supertraits)
            .find(|bound| bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator));
        let Some(record) = stepped.and_then(|bound| self.iterator_record(bound, span)) else {
            return self.rejected(
                span,
                "rydshift: an iterator object without its Iterator proof",
            );
        };
        let record = if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator) {
            record
        } else {
            let Some(own) = self.trait_record(proof, span) else {
                return self.js.undefined();
            };
            self.js.spread([record, own])
        };
        let glue = owned.and_then(|owned| self.drop_function(owned));
        self.js.call(
            self.runtime_member(
                RuntimeValue::Iter,
                IteratorMethod::from_record(self.program.integers).as_str(),
            ),
            [iterator, record].into_iter().chain(glue),
        )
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
