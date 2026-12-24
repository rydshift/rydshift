//! `Cow`: what it borrows or what owns one, which the runtime tells apart.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::AdtField;
use super::super::runtime::trait_records::TraitRecordMember;
use super::super::types::boxed::boxed_mutable_reference;

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime's member for `function`, a method of `Cow`, called on `arguments`: none for a
    /// function of no `Cow`.
    pub(crate) fn cow_member(
        &self,
        function: LibraryFunction,
        arguments: &[&Expression],
    ) -> Option<&'static str> {
        if !matches!(
            function,
            LibraryFunction::CowIntoOwned | LibraryFunction::CowToMut
        ) {
            return None;
        }
        let Type::Std(StdType::Cow, parts) =
            arguments.first().map(|cow| cow.ty.peel_references())?
        else {
            return None;
        };
        Some(if function == LibraryFunction::CowIntoOwned {
            "intoOwned"
        } else if parts
            .get(1)
            .is_some_and(|owned| boxed_mutable_reference(owned, self.index))
        {
            "toMutRef"
        } else {
            "toMut"
        })
    }

    /// `Deref` of a `Cow`, `cow`: what it borrows, or the borrow of what it owns, by the
    /// `ToOwned` of what it borrows, which the impl `proof` is bound by.
    pub(crate) fn cow_deref(
        &self,
        proof: &Proof,
        cow: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let owning = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned))
            .and_then(|owning| self.trait_record(owning, span));
        let held = match proof.trait_ref.self_ty.peel_references() {
            Type::Std(StdType::Cow, parts) => parts
                .first()
                .filter(|borrowed| self.addressed_pointee(borrowed)),
            _ => None,
        };
        // Generic code holds what it was handed, the `Ref` or an object, which lies in itself.
        let member = if matches!(held, Some(Type::Parameter(_) | Type::Projection { .. })) {
            "derefKept"
        } else if held.is_some() {
            "derefHeld"
        } else {
            "deref"
        };
        match owning {
            Some(owning) => self.js.call(
                self.runtime_member(RuntimeValue::Cow, member),
                [cow, owning],
            ),
            None => self.rejected(
                span,
                "rydshift: `deref` of a `Cow` without the `ToOwned` it borrows by",
            ),
        }
    }

    /// The record of `proof`, an impl a `Cow` is bound by, as the `Cow` takes it: where its borrow keeps
    /// the place of what it borrows, the first, of what it borrows, is a reference's to that, and its
    /// `ToOwned` is by that reference.
    pub(crate) fn cow_part_record(
        &self,
        proof: &Proof,
        first: bool,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let borrowed = &proof.trait_ref.self_ty;
        let owning = proof.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned);
        if !self.addressed_pointee(borrowed) || !(first || owning) {
            return self.trait_record(proof, span);
        }
        if owning {
            let record = self.trait_record(proof, span)?;
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Cow, "HeldOwned"),
                [record],
            ));
        }
        let reference = |ty: &Type| Type::Reference {
            mutable: false,
            pointee: Ty::new(ty.clone()),
        };
        let of_borrow = TraitRef::of_types(
            proof.trait_ref.trait_id,
            reference(borrowed),
            proof.trait_ref.types().map(reference).collect(),
        );
        self.trait_record(&Proof::standard(of_borrow, vec![proof.clone()]), span)
    }

    /// `Cow::from` of `source`: a vector or a `String` is owned, and a borrow of a slice, an
    /// array, a vector, text or a `String` is borrowed, a `String` held as an object as its text.
    pub(super) fn cow_from(
        &self,
        source: &Type,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(value) = self.operands(arguments).into_iter().next() else {
            return self.rejected(span, "rydshift: `Cow::from` without its value");
        };
        self.cow_made(source, value)
    }

    /// `Cow::from` of `value`, of `source`: owned where it is a `String` or a vector, and
    /// borrowed where it is what a `Cow` borrows.
    pub(crate) fn cow_made(&self, source: &Type, value: JsExpression<'a>) -> JsExpression<'a> {
        let owned = matches!(source, Type::Std(StdType::Vec | StdType::String, _))
            || matches!(source, Type::Std(StdType::Path(path), _) if path.owns())
            || matches!(source, Type::Std(StdType::CStr(CStrType::CString), _));
        let (variant, value) = if owned {
            (TaggedVariant::CowOwned, value)
        } else {
            (TaggedVariant::CowBorrowed, self.text_of(value, source))
        };
        self.js.object([
            (
                AdtField::Tag.as_str().to_string(),
                self.js.string(variant.tag()),
            ),
            ("0".to_string(), value),
        ])
    }

    /// The record of `PartialEq` between a `Cow` of `str` and text of another type, `str` or a
    /// `String`, either side first: what each dereferences to, compared.
    pub(crate) fn cow_text_equality(
        &self,
        member: TraitRecordMember,
        trait_ref: &TraitRef,
    ) -> Option<JsExpression<'a>> {
        if member != TraitRecordMember::PartialEq {
            return None;
        }
        let own = trait_ref.self_ty.peel_references();
        let other = trait_ref.types().next()?.peel_references();
        let text_cow = |ty: &Type| matches!(ty, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str));
        let text = |ty: &Type| *ty == Type::Str || matches!(ty, Type::Std(StdType::String, _));
        ((text_cow(own) && text(other)) || (text(own) && text_cow(other)))
            .then(|| self.runtime_member(RuntimeValue::Cow, "PartialEqText"))
    }
}
