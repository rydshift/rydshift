//! A call of a method of `fmt::Write` or `io::Write` on a writer the runtime does not write to
//! itself: through the record of its impl, which a crate's impl, a bound or the runtime hands, the
//! blanket impls for `&mut W` and `Box<W>` being `W`'s with the writer they hold.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::trait_records::TraitMethod;

/// How a method borrows the reader or writer it is called on.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Receiver {
    /// `&self`: a shared borrow, which holds a `&mut` writer as the writer it borrows.
    Shared,
    /// `&mut self`: a mutable borrow, a reference object where what it borrows is a `&mut`.
    Mutable,
}

impl Receiver {
    /// How `member` borrows what it is called on.
    const fn of(member: TraitMethod) -> Self {
        if matches!(
            member,
            TraitMethod::IsReadVectored | TraitMethod::IsWriteVectored
        ) {
            Self::Shared
        } else {
            Self::Mutable
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `member` of the writer `arguments` borrows first, of the impl of `trait_id` `proof`
    /// selects, handed the rest of `arguments`.
    pub(super) fn write_call(
        &self,
        trait_id: StdTrait,
        member: TraitMethod,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values = self.operands(arguments).into_iter();
        let Some(writer) = values.next() else {
            return self.rejected(span, "rydshift: a write without its writer");
        };
        self.written_through(trait_id, member, proof, writer, values.collect(), span)
    }

    /// `member` of `writer`, a `&mut` of the type `proof` proves `trait_id` of.
    fn written_through(
        &self,
        trait_id: StdTrait,
        member: TraitMethod,
        proof: &Proof,
        writer: JsExpression<'a>,
        values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (writer, proof) = self.held_through(trait_id, proof, writer, Receiver::of(member));
        self.record_write(member, proof, writer, values, span)
    }

    /// `writer`, a `&mut` of the type `proof` proves `trait_id` of, as what holds the impl: the
    /// blanket impls of a borrow and a box are those of what they hold, which their proof nests,
    /// read out of a borrow that is a reference object.
    pub(super) fn held_through<'p>(
        &self,
        trait_id: StdTrait,
        proof: &'p Proof,
        writer: JsExpression<'a>,
        receiver: Receiver,
    ) -> (JsExpression<'a>, &'p Proof) {
        let held = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(trait_id));
        let forwarded = matches!(
            proof.trait_ref.self_ty,
            Type::Reference { mutable: true, .. }
        );
        let boxed = matches!(proof.trait_ref.self_ty, Type::Std(StdType::Box, _));
        let (Some(held), ProofSource::Standard, true) = (held, &proof.source, forwarded || boxed)
        else {
            return (writer, proof);
        };
        let inner = if forwarded
            && receiver == Receiver::Mutable
            && self.reference_is_boxed(&proof.trait_ref.self_ty)
        {
            self.js.member(writer, ReferenceField::Value.as_str())
        } else {
            writer
        };
        self.held_through(trait_id, held, inner, receiver)
    }

    /// The record of the impl `proof` selects, as a call of it from the program takes it: the
    /// standard library's own counts as the runtime does, which the call's crossing converts.
    pub(super) fn called_record(&self, proof: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if matches!(proof.source, ProofSource::Standard)
            && proof.trait_ref.trait_id != TraitId::Std(StdTrait::Seek)
        {
            self.runtime_record(proof, span)
        } else {
            self.trait_record(proof, span)
        }
    }

    /// `member` of `writer`, through the record of the impl `proof` selects.
    fn record_write(
        &self,
        member: TraitMethod,
        proof: &Proof,
        writer: JsExpression<'a>,
        values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = self.called_record(proof, span) else {
            return self.js.undefined();
        };
        // A record takes the reader or writer as its `&mut self` is held: a value-like one as a
        // reference object, which a method of `&self` is handed holding the value it reads.
        let writer = if matches!(
            member,
            TraitMethod::IsReadVectored | TraitMethod::IsWriteVectored
        ) && self.reference_is_boxed(&proof.trait_ref.self_ty)
        {
            self.js.call(self.runtime(RuntimeValue::CellRef), [writer])
        } else {
            writer
        };
        self.js.call(
            self.js.member(record, member.as_str()),
            std::iter::once(writer).chain(values),
        )
    }
}
