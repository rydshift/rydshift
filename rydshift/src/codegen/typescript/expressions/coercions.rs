//! Coercions whose runtime representation changes.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::{DynDrop, DynField};
use super::super::runtime::ordering::TraitRecordMember;
use crate::ir::call::{Proof, ProofSource, TraitId};
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn trait_object(
        &self,
        data: JsExpression<'a>,
        trait_id: TraitId,
        proof: &Proof,
        owned: Option<&Type>,
        span: SpanId,
    ) -> JsExpression<'a> {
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
            .and_then(|owned| self.drop_function(owned, span))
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
            (DynField::Vtable.as_str().to_string(), vtable),
        ])
    }

    /// `Box<dyn Error>` made from text. The standard library wraps it in a private error whose
    /// `Display` and `Debug` are the text's and which has no source.
    pub(in crate::codegen::typescript) fn text_error(
        &self,
        text: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let record = |member: TraitRecordMember| {
            (
                member.as_str().to_string(),
                self.runtime_member(RuntimeValue::Str, member.as_str()),
            )
        };
        let vtable = js.object([
            (
                TraitRecordMember::Error.as_str().to_string(),
                js.object(Vec::new()),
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
                DynField::Vtable.as_str().to_string(),
                self.js
                    .object_of_spreads(vec![source_vtable, target_record]),
            ),
        ])
    }
}
