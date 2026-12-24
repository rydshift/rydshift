//! What the standard library's iterators are to how it may read them by position, and to what
//! each item a flattening flattens holds: both choose paths Rust's adapters take.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{ArrayLength, Type};

use super::super::TsCodegen;
use super::super::index_number;
use super::super::runtime::iterator::{Access, HoldsField, HoldsKind};

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `ty` is `Copy`, as far as the standard library tells what its iterators may read
    /// by position: a primitive, a shared reference, and a tuple, an array or an option of
    /// such, or a type of the crate's with an impl of `Copy`. A type parameter is taken not to
    /// be.
    pub(crate) fn is_copy(&self, ty: &Type) -> bool {
        match ty {
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: false, .. } => true,
            Type::Tuple(parts) => parts.iter().all(|part| self.is_copy(part)),
            Type::Array { element, .. } => self.is_copy(element),
            Type::Std(StdType::Option, parts) => parts.iter().all(|part| self.is_copy(part)),
            Type::Adt(symbol, _, _) => self
                .index
                .implementation(TraitId::Std(StdTrait::Copy), *symbol)
                .is_some(),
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

    /// Whether `ty` is `TrivialClone`, which the standard library's clones of slices, vectors
    /// and arrays specialize on to copy rather than call `clone`: what `Copy` is, but for a type
    /// of the crate's, which is only where it derives both `Clone` and `Copy`.
    pub(super) fn trivially_clone(&self, ty: &Type) -> bool {
        match ty {
            Type::Tuple(parts) => parts.iter().all(|part| self.trivially_clone(part)),
            Type::Array { element, .. } => self.trivially_clone(element),
            Type::Std(StdType::Option, parts) => {
                parts.iter().all(|part| self.trivially_clone(part))
            }
            Type::Adt(symbol, _, _) => self
                .index
                .implementation(TraitId::Std(StdTrait::TrivialClone), *symbol)
                .is_some(),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: false, .. } => true,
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

    /// How the standard library may read what a collection of `ty` makes an iterator of, where
    /// that is not the runtime's default: a borrowed one lends by a slice's iterator, read
    /// wherever, and an owned one of `Copy` elements gives them up to be read uncoerced.
    pub(super) fn reading(&self, ty: &Type) -> Option<Access> {
        if let Type::Reference { pointee, .. } = ty
            && matches!(
                pointee.peel_references(),
                Type::Std(StdType::Vec, _) | Type::Slice(_) | Type::Array { .. }
            )
        {
            return Some(Access::Coercible);
        }
        let element = if let Type::Std(StdType::Vec, parts) = ty {
            parts.first()
        } else if let Type::Array { element, .. } = ty {
            Some(element.as_ref())
        } else {
            None
        };
        element
            .filter(|element| self.is_copy(element))
            .map(|_| Access::Positional)
    }

    /// The runtime's `Holds` of what each item of `inner` holds, as Rust's flattening tells from
    /// its type, where it is not any number: an array's length, or at most one for an option, a
    /// result or an array of no item or one given up.
    pub(crate) fn holds(&self, inner: &Type) -> Option<JsExpression<'a>> {
        let held = |kind: HoldsKind, size: Option<u64>| {
            let mut fields = vec![(
                HoldsField::Kind.as_str().to_owned(),
                self.js.string(kind.as_str()),
            )];
            if let Some(size) = size.and_then(|size| usize::try_from(size).ok()) {
                fields.push((
                    HoldsField::Size.as_str().to_owned(),
                    self.js.number(index_number(size)),
                ));
            }
            self.js.object(fields)
        };
        if let Type::Array {
            length: ArrayLength::Constant(size),
            ..
        } = inner
            && *size <= 1
        {
            return Some(held(HoldsKind::AtMostOne, Some(*size)));
        }
        if let Type::Array {
            length: ArrayLength::Constant(size),
            ..
        } = inner.peel_references()
        {
            return Some(held(HoldsKind::Fixed, Some(*size)));
        }
        if let Type::Std(StdType::Option | StdType::Result, _) = inner.peel_references() {
            return Some(held(HoldsKind::AtMostOne, None));
        }
        None
    }
}
