//! How a vtable holds a method of its trait by how the method takes its receiver.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::TraitMethod;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{TraitObject, Type};

use super::{ObjectShape, Receiver, fixing, is_self};
use crate::SwiftCodegen;
use crate::items::inout::requirement_place;

/// How a method takes its receiver, where a vtable can hold it.
fn receiver_of(receiver: &Type) -> Option<Receiver> {
    match receiver {
        Type::Reference {
            mutable: false,
            pointee,
        } if is_self(pointee) => Some(Receiver::Shared),
        Type::Reference {
            mutable: true,
            pointee,
        } if is_self(pointee) => Some(Receiver::Mutable),
        Type::Std(StdType::Box, held) if held.first().is_some_and(is_self) => Some(Receiver::Boxed),
        Type::Std(StdType::Rc, held) if held.first().is_some_and(is_self) => {
            Some(Receiver::Counted)
        }
        // A pin is what it pins, which Swift never moves.
        Type::Std(StdType::Pin, held) => held.first().and_then(receiver_of),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::TraitObject(_)
        | Type::Host(_) => None,
    }
}

impl SwiftCodegen<'_> {
    /// How a trait object's vtable holds `method` of its trait, whose associated types
    /// `opened` stand for, and whether it declares bounds of its own on the trait's parameters:
    /// none where Rust leaves it out (generic, or bound on `Self`, as by `Self: Sized`), where it
    /// takes its receiver other than by reference or in a box, or where what it takes or gives
    /// names `Self` other than by those.
    pub(super) fn object_receiver(
        &self,
        method: &TraitMethod,
        shape: &ObjectShape<'_>,
        opened: &TraitObject,
    ) -> Option<(Receiver, bool)> {
        let generic = method.generics.params.iter().any(|param| !param.id.is_self);
        let handed: Vec<&TraitRef> = method
            .generics
            .bounds
            .iter()
            .filter(|bound| {
                (bound.trait_id == TraitId::Std(StdTrait::Sized) && is_self(&bound.self_ty))
                    || self.witnessed(bound)
            })
            .collect();
        let of_self = handed.iter().any(|bound| {
            let mut named = Vec::new();
            bound.self_ty.collect_parameters(&mut named);
            for argument in bound.types() {
                argument.collect_parameters(&mut named);
            }
            named.iter().any(|parameter| parameter.is_self)
        });
        let (receiver, rest) = method.params.split_first()?;
        let mut mentioned = Vec::new();
        for ty in rest.iter().chain(std::iter::once(&method.output)) {
            fixing(ty, shape, opened).collect_parameters(&mut mentioned);
        }
        if generic || of_self || !mentioned.is_empty() {
            return None;
        }
        let kind = match receiver_of(receiver)? {
            Receiver::Mutable if requirement_place(method, 0).is_some() => Receiver::Passed,
            Receiver::Shared if self.kept_receiver(method) => Receiver::Kept,
            kind @ (Receiver::Shared
            | Receiver::Kept
            | Receiver::Mutable
            | Receiver::Passed
            | Receiver::Boxed
            | Receiver::Counted) => kind,
        };
        Some((kind, !handed.is_empty()))
    }
}
