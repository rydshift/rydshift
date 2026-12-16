//! Which of Rust's types are `Copy`, as far as the standard library's iterators read by position,
//! and which hold a closure a copy makes again.

use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{Cloning, Type};

use crate::SwiftCodegen;

impl SwiftCodegen<'_> {
    /// Whether `ty` is `Copy`, as far as the standard library tells what its iterators may
    /// read by position: a primitive, or a `NonZero`, a `Wrapping` or a `Saturating` of one, a
    /// shared reference, and a tuple, an
    /// array or an option of such, or a type of the crate's with an impl of `Copy`.
    pub(crate) fn is_copy(&self, ty: &Type) -> bool {
        match ty {
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: false, .. }
            | Type::Std(
                StdType::NonZero | StdType::Wrapping | StdType::Saturating | StdType::PanicLocation,
                _,
            ) => true,
            Type::Tuple(parts) => parts.iter().all(|part| self.is_copy(part)),
            Type::Array { element, .. } => self.is_copy(element),
            Type::Std(StdType::Option, parts) => parts.iter().all(|part| self.is_copy(part)),
            Type::Adt(symbol, _, _) => self
                .context
                .index
                .implements(*symbol, TraitId::Std(StdTrait::Copy)),
            Type::Str
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => false,
        }
    }
}

impl SwiftCodegen<'_> {
    /// Whether `ty` is `TrivialClone`, which the standard library's clones of slices, vectors
    /// and arrays specialize on to copy rather than call `clone`: what `Copy` is, but for a type
    /// of the crate's, which is only where it derives both `Clone` and `Copy`.
    pub(crate) fn trivially_clone(&self, ty: &Type) -> bool {
        match ty {
            Type::Tuple(parts) => parts.iter().all(|part| self.trivially_clone(part)),
            Type::Array { element, .. } => self.trivially_clone(element),
            Type::Std(StdType::Option, parts) => {
                parts.iter().all(|part| self.trivially_clone(part))
            }
            Type::Adt(symbol, _, _) => self
                .context
                .index
                .implements(*symbol, TraitId::Std(StdTrait::TrivialClone)),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Str
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => self.is_copy(ty),
        }
    }
}

/// Whether a value of `ty` holds a closure a clone makes again, which a copy of the value would
/// have to make again too. What a reference refers to is shared by its copy, as Rust's is.
pub(crate) fn holds_remade(ty: &Type) -> bool {
    match ty {
        Type::Function { cloning, .. } => *cloning == Cloning::Remakes,
        Type::Tuple(parts) | Type::Adt(_, parts, _) | Type::Std(_, parts) => {
            parts.iter().any(holds_remade)
        }
        Type::Array { element, .. } => holds_remade(element),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Slice(_)
        | Type::TraitObject(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => false,
    }
}
