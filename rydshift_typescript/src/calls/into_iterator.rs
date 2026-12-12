//! The record of `IntoIterator`: how generic code, and an adapter handed a value of the
//! program's, makes an iterator of a value and steps it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType};

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::TraitMethod;
use super::std_trait_items::into_iterator_item;

impl<'a> TsCodegen<'_, 'a> {
    /// `{ intoIter, intoIter_0 }` for `bound`, a proof of `IntoIterator` of a type of the
    /// standard library's: its `into_iter`, and the record of `Iterator` of what that makes,
    /// with the glue of both associated types.
    pub(crate) fn iterable_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let self_ty = &bound.trait_ref.self_ty;
        let Some(made) = bound
            .nested
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator))
        else {
            self.error(
                span,
                "rydshift: an `IntoIterator` proof without the proof of what it makes",
            );
            return None;
        };
        let iterator = &made.trait_ref.self_ty;
        let value = RecordParameter::Value.as_str();
        // An iterator is what it makes; a collection makes one by its own `into_iter`.
        let into_iter = if iterator == self_ty {
            js.ident(value)
        } else {
            let Some(item) = into_iterator_item(self_ty) else {
                self.error(
                    span,
                    "rydshift: this impl of a standard trait is not generated",
                );
                return None;
            };
            // The standard library's calls read only the types of what they are handed.
            let operand = Expression {
                kind: ExpressionKind::Literal(Literal::Unit),
                ty: self_ty.clone(),
                span,
            };
            self.std_call_with(
                StdCall {
                    item,
                    impls: &[],
                    layouts: None,
                    caller: None,
                    site: None,
                },
                &[&operand],
                iterator,
                span,
                vec![js.ident(value)],
            )
        };
        let mut members = vec![
            (
                TraitMethod::IntoIter.as_str().to_string(),
                js.arrow_expr(
                    vec![JsParam {
                        name: value.to_string(),
                        ty: Some(self.compile_type(self_ty)),
                        optional: false,
                    }],
                    into_iter,
                ),
            ),
            (
                self.associated_bound_member_name(
                    &AssociatedTypeId::Std(StdAssociatedType::IntoIter),
                    0,
                )?,
                self.iterator_record(made, span)?,
            ),
        ];
        if let Some(glue) = self.drop_function(iterator)
            && let Some(member) = self
                .associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::IntoIter))
        {
            members.push((member, glue));
        }
        if let Some(member) =
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item))
        {
            let glue = match iterator
                .iterator_item()
                .and_then(|item| self.drop_function(item))
            {
                Some(glue) => Some(glue),
                None if self.iterator_record_types_item_glue(made) => self
                    .iterator_record(made, span)
                    .map(|record| js.member(record, &member)),
                None => None,
            };
            if let Some(glue) = glue {
                members.push((member, glue));
            }
        }
        Some(js.object(members))
    }

    /// `value` as the runtime's `Iter`: made by its own `into_iter`, which `bound` proves,
    /// stepped by the `next` of what that makes, and dropped with that one's glue.
    pub(crate) fn iterated_value(
        &self,
        value: JsExpression<'a>,
        bound: &Proof,
        extensions: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let made = AssociatedTypeId::Std(StdAssociatedType::IntoIter);
        let record = self.trait_record(bound, span)?;
        let held = self.temp("iterable");
        self.push(js.let_decl(&held, None, Some(record), true));
        let member = |name: String| js.member(js.ident(&held), &name);
        // A record the standard library's impl selects has the glue of what it makes where
        // that has some; any other names it in its type, as a dictionary's member.
        let glue = match bound.source {
            ProofSource::Standard | ProofSource::Builtin => bound
                .nested
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator))
                .and_then(|proof| self.drop_function(&proof.trait_ref.self_ty)),
            ProofSource::Local(_)
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {
                Some(member(self.associated_drop_member_name(&made)?))
            }
        };
        // What it makes steps from the back and says its length by the records of what it is
        // beside an iterator.
        let iterating = member(self.associated_bound_member_name(&made, 0)?);
        let joined: Vec<_> = extensions
            .iter()
            .filter_map(|extension| self.trait_record(extension, span))
            .collect();
        let stepping = if joined.is_empty() {
            iterating
        } else {
            js.spread(std::iter::once(iterating).chain(joined))
        };
        let stepping = self.proved_items(stepping, bound, span);
        Some(
            js.call(
                self.runtime_member(
                    RuntimeValue::Iter,
                    IteratorMethod::from_record(self.program.integers).as_str(),
                ),
                [
                    js.call(member(TraitMethod::IntoIter.as_str().to_string()), [value]),
                    stepping,
                ]
                .into_iter()
                .chain(glue),
            ),
        )
    }
}
