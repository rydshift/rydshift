//! What a member of an impl's record takes of generic code, which holds a mutable reference to
//! what it does not know as a reference object.

use std::borrow::Cow;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::item::TraitMethod;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::index::CrateIndex;
use crate::types::boxed::boxed_mutable_reference;

/// Whether `concrete`, a parameter of an impl's function, is a mutable reference that the impl
/// keeps as the object itself, where the trait declares `declared`, a mutable reference to a
/// type parameter.
pub(in crate::items::impl_records) fn object_reference(
    declared: &Type,
    concrete: &Type,
    index: &CrateIndex<'_>,
) -> bool {
    matches!(
        unpinned(declared),
        Type::Reference { mutable: true, pointee }
            if matches!(pointee.as_ref(), Type::Parameter(_) | Type::Projection { .. })
    ) && held_object(concrete, index)
}

/// `ty` without the `Pin` around a mutable reference, which is the reference.
pub(super) fn unpinned(ty: &Type) -> &Type {
    if let Type::Std(StdType::Pin, parts) = ty
        && let [reference @ Type::Reference { mutable: true, .. }] = parts.as_slice()
    {
        return reference;
    }
    ty
}

/// Whether `concrete` is a mutable reference to an object, pinned or not, which the reference
/// is.
pub(super) fn held_object(concrete: &Type, index: &CrateIndex<'_>) -> bool {
    matches!(
        unpinned(concrete),
        Type::Reference { mutable: true, pointee }
            if !matches!(
                pointee.as_ref(),
                Type::Parameter(_) | Type::Projection { .. } | Type::Function { .. } | Type::TraitObject(_)
            ) && !boxed_mutable_reference(pointee, index)
    )
}

impl<'a> TsCodegen<'_, 'a> {
    /// For each parameter of an impl's method that holds references inside what it takes, what
    /// makes those generic code made what the impl holds. `either` says which parameters are such
    /// a reference themselves.
    pub(super) fn member_mappings(
        &self,
        declared: Option<&TraitMethod>,
        parameters: &[Cow<'_, Type>],
        either: &[bool],
        span: SpanId,
    ) -> Vec<Option<JsExpression<'a>>> {
        parameters
            .iter()
            .zip(either)
            .enumerate()
            .map(|(index, (ty, either))| {
                let declared = declared?.params.get(index)?;
                if *either {
                    return None;
                }
                self.given_mapping(Some(declared), ty, span)
            })
            .collect()
    }
}
