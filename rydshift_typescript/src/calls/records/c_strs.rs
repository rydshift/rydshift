//! The records of the standard library's impls of C strings: the runtime's `CStr` namespace,
//! whose values are the bytes of a C string with its nul, and the namespaces of the errors of
//! making one.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::{CStrType, c_str_type};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::trait_records::TraitRecordMember;

/// The namespace of the records of `ty`, behind its references, where it is an error of making a
/// C string.
pub(crate) fn c_str_error_namespace(ty: &Type) -> Option<RuntimeValue> {
    c_str_type(ty).and_then(error_namespace)
}

/// The namespace of the records of `ty`, behind its references: a C string's, a box's of one, or
/// an error's of making one.
pub(crate) fn c_str_namespace(ty: &Type) -> Option<RuntimeValue> {
    let peeled = ty.peel_references();
    if text(peeled) || holds(peeled, StdType::Box) || is(peeled, CStrType::Display) {
        return Some(RuntimeValue::CStr);
    }
    c_str_error_namespace(ty)
}

/// The namespace of the records of an error of making a C string.
const fn error_namespace(kind: CStrType) -> Option<RuntimeValue> {
    match kind {
        CStrType::NulError => Some(RuntimeValue::NulError),
        CStrType::FromVecWithNulError => Some(RuntimeValue::FromVecWithNulError),
        CStrType::IntoStringError => Some(RuntimeValue::IntoStringError),
        CStrType::FromBytesWithNulError => Some(RuntimeValue::FromBytesWithNulError),
        CStrType::FromBytesUntilNulError => Some(RuntimeValue::FromBytesUntilNulError),
        CStrType::CStr | CStrType::CString | CStrType::Display => None,
    }
}

/// Whether `ty`, behind its references, is the bytes of a C string or what owns them.
fn text(ty: &Type) -> bool {
    c_str_type(ty).is_some_and(CStrType::is_text)
}

/// Whether `ty` is exactly `kind`, not behind a reference.
fn is(ty: &Type, kind: CStrType) -> bool {
    matches!(ty, Type::Std(StdType::CStr(held), _) if *held == kind)
}

/// Whether `ty` is `holder` of a `CStr`: a box or a `Cow`.
fn holds(ty: &Type, holder: StdType) -> bool {
    matches!(ty, Type::Std(standard, held)
        if *standard == holder && held.first().is_some_and(|inner| is(inner, CStrType::CStr)))
}

/// Whether `ty` is read as the bytes of a C string by a comparison: a C string, a borrow of one,
/// or a `Cow` of one.
fn compared(ty: &Type) -> bool {
    text(ty) || holds(ty.peel_references(), StdType::Cow)
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `member` of the standard impl `trait_ref` names, where it is one of a C
    /// string's or of an error of making one.
    pub(crate) fn c_str_record(
        &self,
        member: TraitRecordMember,
        trait_ref: &TraitRef,
    ) -> Option<JsExpression<'a>> {
        let own = &trait_ref.self_ty;
        let peeled = own.peel_references();
        if let Some(namespace) = c_str_error_namespace(own) {
            // The errors that are `Copy` are copied as they are cloned.
            let name = if member == TraitRecordMember::Copy {
                TraitRecordMember::Clone
            } else {
                member
            };
            let derived = [
                TraitRecordMember::Debug,
                TraitRecordMember::Display,
                TraitRecordMember::Clone,
                TraitRecordMember::PartialEq,
                TraitRecordMember::Error,
            ];
            return derived
                .contains(&name)
                .then(|| self.runtime_member(namespace, name.as_str()));
        }
        // `CStr`'s only index is from a position, before the end of its nul.
        if member == TraitRecordMember::Index
            && is(peeled, CStrType::CStr)
            && matches!(
                trait_ref.arguments.first(),
                Some(Type::Std(StdType::RangeFrom, _))
            )
        {
            return Some(self.runtime_member(RuntimeValue::CStr, "IndexFrom"));
        }
        let lent_c_str =
            matches!(own, Type::Reference { pointee, .. } if is(pointee, CStrType::CStr));
        let applies = (member == TraitRecordMember::PartialEq
            && compared(own)
            && trait_ref.arguments.first().is_some_and(compared))
            || ([
                TraitRecordMember::PartialOrd,
                TraitRecordMember::Ord,
                TraitRecordMember::Hash,
            ]
            .contains(&member)
                && text(own))
            || (member == TraitRecordMember::Debug
                && (c_str_type(own).is_some() || holds(peeled, StdType::Box)))
            || (member == TraitRecordMember::Display && is(peeled, CStrType::Display))
            || (member == TraitRecordMember::Clone
                && (is(peeled, CStrType::CString) || holds(peeled, StdType::Box)))
            || (member == TraitRecordMember::Default
                && (is(own, CStrType::CString) || holds(own, StdType::Box) || lent_c_str))
            || (member == TraitRecordMember::FromStr && is(own, CStrType::CString))
            // `CString`'s only index is `..`, the C string it owns.
            || (member == TraitRecordMember::Index
                && is(peeled, CStrType::CString)
                && matches!(
                    trait_ref.arguments.first(),
                    Some(Type::Std(StdType::RangeFull, _))
                ));
        applies.then(|| self.runtime_member(RuntimeValue::CStr, member.as_str()))
    }
}
