//! Types fixed by a trait object and its opened protocol.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericArgument;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Type};

use super::{ObjectAssociated, ObjectMember};

fn is_self(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(id) if id.is_self)
}

pub(crate) fn fixing(
    ty: &Type,
    symbol: SymbolId,
    members: &[ObjectAssociated],
    object: &TraitObject,
) -> Type {
    ty.replaced(&|part| match part {
        Type::Projection {
            trait_ref,
            associated,
        } if is_self(&trait_ref.self_ty)
            && (trait_ref.trait_id == TraitId::User(symbol)
                || matches!(associated, AssociatedTypeId::User(_))) =>
        {
            object
                .associated
                .iter()
                .find(|(id, _)| id == associated)
                .map(|(_, value)| value.clone())
        }
        Type::Parameter(parameter) => members.iter().find_map(|member| match &member.id {
            ObjectMember::Parameter(_, id) if id == parameter => member.fixed(object),
            ObjectMember::Parameter(..)
            | ObjectMember::Associated(_)
            | ObjectMember::BoundItem { .. } => None,
        }),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::TraitObject(_)
        | Type::Host(_) => None,
    })
}

/// The object of the trait `symbol` that fixes each of `members` at what `fixed` gives it, and
/// each constant of `template`, the trait's arguments it is opened at, as that names it: no type
/// keeps a constant, so the object is one type whichever it is of.
pub(crate) fn opened_object(
    symbol: SymbolId,
    members: &[ObjectAssociated],
    template: &[GenericArgument],
    fixed: impl Fn(usize, &ObjectAssociated) -> Type,
) -> TraitObject {
    let mut types = Vec::new();
    let mut associated = Vec::new();
    for (index, member) in members.iter().enumerate() {
        let ty = fixed(index, member);
        match &member.id {
            ObjectMember::Parameter(..) => types.push(ty),
            ObjectMember::Associated(id) => associated.push((id.clone(), ty)),
            // What the object fixes an associated type at gives it.
            ObjectMember::BoundItem { .. } => {}
        }
    }
    let mut types = types.into_iter();
    let arguments = template
        .iter()
        .filter_map(|argument| match argument {
            GenericArgument::Type(_) => types.next().map(GenericArgument::Type),
            GenericArgument::Const(constant) => Some(GenericArgument::Const(constant.clone())),
        })
        .collect();
    TraitObject {
        trait_id: TraitId::User(symbol),
        arguments,
        associated,
    }
}
