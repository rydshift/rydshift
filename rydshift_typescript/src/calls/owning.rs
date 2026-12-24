//! `ToString` and `ToOwned`: a value written as text, and an owned value made from a borrow.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type, Tys};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::fmt::FmtMethod;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::trait_records::TraitMethod;
use super::super::runtime::types::RuntimeType;
use super::super::runtime::vec::VecMethod;
use super::string_objects::{Specialization, specializes_to_string};

impl<'a> TsCodegen<'_, 'a> {
    /// A call of `to_string`: written out for the standard library's impl, which writes the
    /// value through its `Display`, and through the record otherwise.
    pub(super) fn text_call(
        &self,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        self.owning_call(proof, arguments, TraitMethod::ToString, span, |value| {
            self.displayed(value, proof, span)
        })
    }

    /// A call of `to_owned`: written out for the standard library's impls, and through the
    /// record otherwise.
    pub(super) fn owned_call(
        &self,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        self.owning_call(proof, arguments, TraitMethod::ToOwned, span, |value| {
            self.owned(value, proof, span)
        })
    }

    /// A call of `clone_into`, through the impl's record: the standard library's made here, which
    /// writes its own, and any other's, which writes its own where it has one.
    pub(super) fn cloned_into_call(
        &self,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let record = if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin) {
            self.owned_record(proof, span)
        } else {
            self.trait_record(proof, span)
        };
        let Some(record) = record else {
            return self.js.undefined();
        };
        let mut operands = vec![record];
        operands.extend(self.operands(arguments));
        self.js.call(
            self.runtime_member(RuntimeValue::Cow, TraitMethod::CloneInto.as_str()),
            operands,
        )
    }

    /// The `clone_into` of a standard impl of `ToOwned`, where it writes its own: text, a slice,
    /// operating-system text and a path, and a value `Clone` makes. A `CStr`'s is the provided one.
    fn standard_clone_into(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let self_ty = &bound.trait_ref.self_ty;
        let value = self.js.ident(RecordParameter::Value.as_str());
        let target = self.js.ident(CLONE_TARGET);
        let (function, operands) = match self_ty {
            Type::Str if self.holds_string_objects() => ("cloneIntoString", vec![value, target]),
            Type::Str => ("cloneIntoText", vec![value, target]),
            Type::Std(StdType::Path(path), _) if path.is_text() => {
                ("cloneIntoBytes", vec![value, target])
            }
            Type::Std(StdType::CStr(CStrType::CStr), _) => return None,
            _ => {
                let clone = bound
                    .nested
                    .iter()
                    .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone))?;
                // Elements that are `TrivialClone` are copied, as the library's specialization does.
                if let Type::Slice(element) = self_ty
                    && self.trivially_clone(element)
                {
                    let mut operands = vec![value, target];
                    operands.extend(self.copy_function(element, &[], span));
                    return Some(self.clone_into_member(bound, "copyIntoSlice", operands));
                }
                let record = self.trait_record(clone, span)?;
                let (function, dropped) = match self_ty {
                    Type::Slice(element) => ("cloneIntoSlice", element.as_ref()),
                    _ => ("cloneIntoValue", self_ty),
                };
                let mut operands = vec![record, value, target];
                operands.extend(self.drop_function(dropped));
                (function, operands)
            }
        };
        Some(self.clone_into_member(bound, function, operands))
    }

    /// The `cloneInto` member of a standard record: `function` of the runtime's `Cow`, called
    /// with `operands`, which name the value and the place.
    fn clone_into_member(
        &self,
        bound: &Proof,
        function: &str,
        operands: Vec<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let owned = owned_type(&bound.trait_ref.self_ty);
        let place = JsParam {
            name: CLONE_TARGET.to_string(),
            ty: Some(self.runtime_type_with_arguments(
                RuntimeType::Ref,
                vec![self.generic_argument_type(&owned)],
            )),
            optional: false,
        };
        self.js.arrow_expr(
            vec![self.value_parameter(bound), place],
            self.js
                .call(self.runtime_member(RuntimeValue::Cow, function), operands),
        )
    }

    /// The record of the standard impl of `ToString`.
    pub(crate) fn text_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let text = self.displayed(self.js.ident(parameter), bound, span)?;
        Some(self.js.object([(
            TraitMethod::ToString.as_str().to_string(),
            self.js.arrow_expr(vec![self.value_parameter(bound)], text),
        )]))
    }

    /// The record of a standard impl of `ToOwned`, with the nested `Borrow` record of what it
    /// makes as the impl's `Self`, and the glue of what it makes where that needs dropping.
    pub(crate) fn owned_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let parameter = RecordParameter::Value.as_str();
        let owned = self.owned(self.js.ident(parameter), bound, span)?;
        let made = owned_type(&bound.trait_ref.self_ty);
        let mut members = vec![(
            TraitMethod::ToOwned.as_str().to_string(),
            self.js.arrow_expr(vec![self.value_parameter(bound)], owned),
        )];
        if let Some(cloned_into) = self.standard_clone_into(bound, span) {
            members.push((TraitMethod::CloneInto.as_str().to_string(), cloned_into));
        }
        let glue = self.drop_function(&made);
        let member =
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Owned));
        if let (Some(glue), Some(member)) = (glue, member) {
            members.push((member, glue));
        }
        let owned_ty = owned_type(&bound.trait_ref.self_ty);
        let mut borrow = Proof::standard(
            TraitRef::of_types(
                TraitId::Std(StdTrait::View(ViewTrait::Borrow)),
                owned_ty,
                vec![bound.trait_ref.self_ty.clone()],
            ),
            Vec::new(),
        );
        borrow.elements.clone_from(&bound.elements);
        let lending = StdTrait::View(ViewTrait::Borrow);
        let record = self.view_record(&borrow, ViewTrait::Borrow, span)?;
        let record = self.with_lent(record, &borrow, lending, span);
        let member =
            self.associated_bound_member_name(&AssociatedTypeId::Std(StdAssociatedType::Owned), 0)?;
        members.push((member, record));
        Some(self.js.object(members))
    }

    fn owning_call(
        &self,
        proof: &Proof,
        arguments: &[&Expression],
        method: TraitMethod,
        span: SpanId,
        standard: impl FnOnce(JsExpression<'a>) -> Option<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin) {
            let Some(value) = self.operands(arguments).into_iter().next() else {
                return self.rejected(span, "rydshift: a call without the value it borrows");
            };
            return standard(value).unwrap_or_else(|| self.js.undefined());
        }
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        self.js.call(
            self.js.member(record, method.as_str()),
            self.operands(arguments),
        )
    }

    /// The parameter of a record's method, a shared borrow of the impl's `Self`.
    fn value_parameter(&self, bound: &Proof) -> JsParam<'a> {
        JsParam {
            name: RecordParameter::Value.as_str().to_string(),
            ty: Some(self.generic_argument_type(&bound.trait_ref.self_ty)),
            optional: false,
        }
    }

    /// `value` written through its `Display`, which the impl is bound by.
    fn displayed(
        &self,
        value: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let formatter = proof
            .nested
            .iter()
            .find(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Display))
            })
            .and_then(|display| self.fmt_formatter(display, span));
        let Some(formatter) = formatter else {
            self.error(span, "rydshift: ToString without its Display impl");
            return None;
        };
        if self.holds_string_objects() {
            return Some(self.object_text(value, proof, formatter, span));
        }
        Some(self.fmt_call(FmtMethod::Display, vec![value, formatter]))
    }

    /// `to_string` of `value` into a `String` held as an object. The standard library
    /// specializes it by the type: the text of a `str`, a `String` or a `Cow<str>`, a `char`'s
    /// and a `bool`'s, an integer's digits in room for any of its values; a reference to any
    /// of them but text, and every other type, writes through its `Display` from no room.
    fn object_text(
        &self,
        value: JsExpression<'a>,
        proof: &Proof,
        formatter: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let self_ty = &proof.trait_ref.self_ty;
        let specialized = specializes_to_string(self_ty);
        let display = proof.nested.iter().find(|nested| {
            nested.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Display))
        });
        let record = match (specialized, display) {
            (Specialization::Possible, Some(display)) => self.fmt_record_for_bound(display, span),
            (Specialization::Possible | Specialization::None, _) => None,
        };
        match record {
            Some(record) => self.js.call(
                self.runtime_member(RuntimeValue::RustString, FmtMethod::ToString.as_str()),
                [value, record],
            ),
            None => self.js.call(
                self.runtime_member(RuntimeValue::RustString, FmtMethod::Display.as_str()),
                [value, formatter],
            ),
        }
    }

    /// An owned value made from `value`, a borrow of the impl's `Self`: a string is its text,
    /// a slice's is a vector of clones of its elements, and anything else is its clone.
    fn owned(
        &self,
        value: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let self_ty = &proof.trait_ref.self_ty;
        if *self_ty == Type::Str && self.holds_string_objects() {
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::From.as_str()),
                [value],
            ));
        }
        if *self_ty == Type::Str {
            return Some(value);
        }
        // Operating-system text and a path own a copy of their bytes, and so does a C string.
        if matches!(self_ty, Type::Std(StdType::Path(path), _) if path.is_text()) {
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::OsStr, "toOsString"),
                [value],
            ));
        }
        if matches!(self_ty, Type::Std(StdType::CStr(CStrType::CStr), _)) {
            return Some(
                self.js
                    .call(self.runtime_member(RuntimeValue::CStr, "toOwned"), [value]),
            );
        }
        let Some(clone) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone))
        else {
            self.error(span, "rydshift: ToOwned without its Clone impl");
            return None;
        };
        if let Type::Slice(element) = self_ty {
            let mut operands = vec![value, self.trait_record(clone, span)?];
            operands.extend(self.drop_function(element));
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Vec, VecMethod::ToVec.as_str()),
                operands,
            ));
        }
        match self.trait_record(clone, span) {
            Some(record) => Some(
                self.js
                    .call(self.js.member(record, TraitMethod::Clone.as_str()), [value]),
            ),
            None => self.clone_value(value, self_ty, Some(clone), span),
        }
    }
}

/// The parameter of a `clone_into` the place it clones into.
const CLONE_TARGET: &str = "target";

/// What the standard impl of `ToOwned` for `self_ty` makes.
fn owned_type(self_ty: &Type) -> Type {
    match self_ty {
        Type::Str => Type::Std(StdType::String, Tys::new(Vec::new())),
        Type::Slice(element) => Type::Std(StdType::Vec, Tys::new(vec![element.as_ref().clone()])),
        Type::Std(StdType::Path(PathType::OsStr), _) => {
            Type::Std(StdType::Path(PathType::OsString), Tys::new(Vec::new()))
        }
        Type::Std(StdType::Path(PathType::Path), _) => {
            Type::Std(StdType::Path(PathType::PathBuf), Tys::new(Vec::new()))
        }
        Type::Std(StdType::CStr(CStrType::CStr), _) => {
            Type::Std(StdType::CStr(CStrType::CString), Tys::new(Vec::new()))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => self_ty.clone(),
    }
}
