//! What the standard library's impls of the operator traits for a primitive give: the operand's
//! own type, of a value or of a borrow of one.

use super::{AssociatedTypeId, StdAssociatedType, Type};
use crate::call::TraitId;
use crate::generics::TraitRef;
use crate::operator::{BinaryOp, UnaryOp};
use crate::std_item::StdTrait;

/// The `Output` the standard library's impl `trait_ref` gives, where it is an operator of a
/// primitive the library implements it for: the primitive, whose borrows it implements it for
/// alike.
pub fn primitive_operator_output(
    trait_ref: &TraitRef,
    associated: &AssociatedTypeId,
) -> Option<Type> {
    if *associated != AssociatedTypeId::Std(StdAssociatedType::Output) {
        return None;
    }
    let operand = trait_ref.self_ty.peel_references();
    let integer = matches!(operand, Type::Int(_));
    let number = integer || matches!(operand, Type::Float(_));
    let signed =
        matches!(operand, Type::Int(int) if int.is_signed()) || matches!(operand, Type::Float(_));
    let same_right = || {
        trait_ref
            .arguments
            .first()
            .is_some_and(|right| right.peel_references() == operand)
    };
    let given = if let TraitId::Std(StdTrait::Unary(op)) = trait_ref.trait_id {
        match op {
            UnaryOp::Not => integer || *operand == Type::Bool,
            UnaryOp::Neg => signed,
        }
    } else if let TraitId::Std(StdTrait::Binary(op)) = trait_ref.trait_id {
        match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
                number && same_right()
            }
            BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor => {
                (integer || *operand == Type::Bool) && same_right()
            }
            BinaryOp::Shl | BinaryOp::Shr => {
                integer
                    && trait_ref
                        .arguments
                        .first()
                        .is_some_and(|right| matches!(right.peel_references(), Type::Int(_)))
            }
            BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => false,
        }
    } else {
        false
    };
    given.then(|| operand.clone())
}
