//! Types fixed by a trait object and its opened protocol.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericArgument;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{TraitObject, Type};

use super::{ObjectAssociated, ObjectMember, ObjectShape};

fn is_self(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(id) if id.is_self)
}

/// `ty`, of the trait the object is of, at what `object` fixes the trait's parameters and the
/// associated types of `Self` at. An object does not say whose an associated type of the standard
/// library's is, so one that several supertraits have is what the trait binds that supertrait's to.
pub(crate) fn fixing(ty: &Type, shape: &ObjectShape<'_>, object: &TraitObject) -> Type {
    ty.replaced(&|part| match part {
        Type::Projection {
            trait_ref,
            associated,
        } if is_self(&trait_ref.self_ty) => {
            let bound = shape
                .bound
                .iter()
                .find(|equality| equality.projection == *part);
            let shared = shape.bound.iter().any(|equality| {
                equality.projection != *part
                    && matches!(
                        &equality.projection,
                        Type::Projection { associated: other, .. } if other == associated
                    )
            });
            let mut fixed = object
                .associated
                .iter()
                .filter(|(id, _)| id == associated)
                .map(|(_, value)| value);
            match (fixed.next(), fixed.next(), bound) {
                (Some(value), None, _) if !shared => Some(value.clone()),
                (_, _, Some(equality)) => Some(fixing(&equality.value, shape, object)),
                (Some(_) | None, _, None) => None,
            }
        }
        Type::Parameter(parameter) => shape.associated.iter().find_map(|member| match &member.id {
            ObjectMember::Parameter(_, id) if id == parameter => member.fixed(object),
            ObjectMember::Parameter(..)
            | ObjectMember::Associated(_)
            | ObjectMember::BoundItem(_) => None,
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
            ObjectMember::BoundItem(_) => {}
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
