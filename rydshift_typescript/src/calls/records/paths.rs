//! The records of operating-system text and paths beside each other: a path compared with any
//! path, `OsStr` or text by its components, and `OsStr` compared with its kin or text by its
//! bytes; and the namespace that holds each type's own records.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::trait_records::TraitRecordMember;

/// What one side of a comparison of text is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    /// A path, a buffer of one, or a `Cow` of a path.
    Path,
    /// `OsStr`, `OsString`, or a `Cow` of an `OsStr`.
    Os,
    /// A `str` or a `String`.
    Text,
}

fn side(ty: &Type) -> Option<Side> {
    match ty.peel_references() {
        Type::Str | Type::Std(StdType::String, _) => Some(Side::Text),
        Type::Std(StdType::Path(PathType::Path | PathType::PathBuf), _) => Some(Side::Path),
        Type::Std(StdType::Path(PathType::OsStr | PathType::OsString), _) => Some(Side::Os),
        Type::Std(StdType::Cow, parts) => match parts.first() {
            Some(Type::Std(StdType::Path(PathType::Path), _)) => Some(Side::Path),
            Some(Type::Std(StdType::Path(PathType::OsStr), _)) => Some(Side::Os),
            Some(_) | None => None,
        },
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Host(_) => None,
    }
}

/// The namespace of the records of a type of `std::path` or of operating-system text, of a
/// path's iterator, or of a box of either text.
pub(crate) fn path_namespace(ty: &Type) -> Option<RuntimeValue> {
    match ty.peel_references() {
        Type::Std(StdType::Path(path), _) => Some(match path {
            PathType::OsStr | PathType::OsString | PathType::Display => RuntimeValue::OsStr,
            PathType::Path | PathType::PathBuf => RuntimeValue::Path,
            PathType::Component => RuntimeValue::PathComponent,
            PathType::Prefix => RuntimeValue::PathPrefix,
            PathType::PrefixComponent => RuntimeValue::PathPrefixComponent,
            PathType::StripPrefixError => RuntimeValue::StripPrefixError,
            PathType::NormalizeError => RuntimeValue::NormalizeError,
        }),
        Type::Std(StdType::Iterated(StdIterator::PathComponents), _) => {
            Some(RuntimeValue::PathComponents)
        }
        Type::Std(StdType::Iterated(StdIterator::PathIter), _) => Some(RuntimeValue::PathIter),
        Type::Std(StdType::Iterated(StdIterator::PathAncestors), _) => {
            Some(RuntimeValue::PathAncestors)
        }
        // A boxed `OsStr` or `Path` is its bytes, whose records are the text's.
        Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Std(StdType::Path(path), _)) if path.is_text()) => {
            held.first().and_then(path_namespace)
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
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Host(_) => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `PartialEq` or `PartialOrd` between text and paths `trait_ref` names, where
    /// either side is a path or an `OsStr`.
    pub(crate) fn path_comparison(
        &self,
        member: TraitRecordMember,
        trait_ref: &TraitRef,
    ) -> Option<JsExpression<'a>> {
        let own = side(&trait_ref.self_ty)?;
        let other = side(trait_ref.types().next()?)?;
        let ordered = if member == TraitRecordMember::PartialOrd {
            true
        } else if member == TraitRecordMember::PartialEq {
            false
        } else {
            return None;
        };
        let (namespace, name) = match (own, other, ordered) {
            (Side::Text, Side::Text, _) => return None,
            (Side::Path, Side::Text, false) => (RuntimeValue::Path, "PartialEqText"),
            (Side::Text, Side::Path, false) => (RuntimeValue::Path, "TextPartialEq"),
            (Side::Path, Side::Text, true) | (Side::Text, Side::Path, true) => return None,
            (Side::Path, _, false) | (_, Side::Path, false) => (RuntimeValue::Path, "PartialEq"),
            (Side::Path, _, true) | (_, Side::Path, true) => (RuntimeValue::Path, "PartialOrd"),
            (Side::Os, Side::Text, false) => (RuntimeValue::OsStr, "PartialEqText"),
            (Side::Text, Side::Os, false) => (RuntimeValue::OsStr, "TextPartialEq"),
            (Side::Os, Side::Text, true) => (RuntimeValue::OsStr, "PartialOrdText"),
            (Side::Text, Side::Os, true) => return None,
            (Side::Os, Side::Os, false) => (RuntimeValue::OsStr, "PartialEq"),
            (Side::Os, Side::Os, true) => (RuntimeValue::OsStr, "PartialOrd"),
        };
        Some(self.runtime_member(namespace, name))
    }
}
