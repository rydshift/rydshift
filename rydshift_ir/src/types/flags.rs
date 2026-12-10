//! Bitflags computed once per interned type node so parameter, projection, function, and
//! trait-object queries run in O(1) without walking concrete subtrees.

use crate::call::ConstArgument;
use crate::generics::{GenericArgument, TraitRef};

use super::{ArrayLength, Captures, Type};

/// Summary flags describing what constructs appear anywhere inside a `Type` or `[Type]`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct TypeFlags(u8);

impl TypeFlags {
    pub const EMPTY: Self = Self(0);
    pub const HAS_TYPE_PARAM: Self = Self(1 << 0);
    pub const HAS_CONST_PARAM: Self = Self(1 << 1);
    pub const HAS_PROJECTION: Self = Self(1 << 2);
    pub const HAS_TRAIT_OBJECT: Self = Self(1 << 3);
    pub const HAS_FUNCTION: Self = Self(1 << 4);

    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }

    pub const fn has_type_param(self) -> bool {
        self.intersects(Self::HAS_TYPE_PARAM)
    }

    pub const fn has_const_param(self) -> bool {
        self.intersects(Self::HAS_CONST_PARAM)
    }

    pub const fn has_any_param(self) -> bool {
        self.intersects(Self::HAS_TYPE_PARAM.union(Self::HAS_CONST_PARAM))
    }

    pub const fn has_projection(self) -> bool {
        self.intersects(Self::HAS_PROJECTION)
    }

    pub const fn has_trait_object(self) -> bool {
        self.intersects(Self::HAS_TRAIT_OBJECT)
    }

    pub const fn has_function(self) -> bool {
        self.intersects(Self::HAS_FUNCTION)
    }

    /// Computes flags for `ty`, reading precomputed flags in O(1) from interned `Ty`/`Tys`
    /// children.
    pub fn of_type(ty: &Type) -> Self {
        match ty {
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => Self::EMPTY,
            Type::Parameter(_) => Self::HAS_TYPE_PARAM,
            Type::Projection { trait_ref, .. } => {
                Self::HAS_PROJECTION.union(Self::of_trait_ref(trait_ref))
            }
            Type::Reference { pointee, .. }
            | Type::RawPointer { pointee, .. }
            | Type::Slice(pointee) => pointee.flags(),
            Type::Tuple(parts) | Type::Std(_, parts) => parts.flags(),
            Type::Array { element, length } => element.flags().union(Self::of_array_length(length)),
            Type::Function {
                params,
                output,
                captures,
                ..
            } => {
                let mut flags = Self::HAS_FUNCTION
                    .union(params.flags())
                    .union(output.flags());
                if let Captures::Owned(owned) = captures {
                    // Preserve `Type::contains_trait_object`'s semantics: `captures` contributes
                    // parameter/projection/function flags, not `HAS_TRAIT_OBJECT`.
                    let owned_flags = Self(owned.flags().0 & !Self::HAS_TRAIT_OBJECT.0);
                    flags = flags.union(owned_flags);
                }
                flags
            }
            Type::TraitObject(object) => {
                let mut flags =
                    Self::HAS_TRAIT_OBJECT.union(Self::of_generic_arguments(&object.arguments));
                for (_, associated) in &object.associated {
                    flags = flags.union(Self::of_type(associated));
                }
                flags
            }
            Type::Adt(_, parts, consts) => {
                let mut flags = parts.flags();
                for constant in consts.iter() {
                    flags = flags.union(Self::of_const_argument(constant));
                }
                flags
            }
            Type::Host(host) => Self::of_slice(host.arguments()),
        }
    }

    pub fn of_slice(types: &[Type]) -> Self {
        let mut flags = Self::EMPTY;
        for ty in types {
            flags = flags.union(Self::of_type(ty));
        }
        flags
    }

    pub fn of_trait_ref(trait_ref: &TraitRef) -> Self {
        Self::of_type(&trait_ref.self_ty).union(Self::of_generic_arguments(&trait_ref.arguments))
    }

    fn of_generic_arguments(arguments: &[GenericArgument]) -> Self {
        let mut flags = Self::EMPTY;
        for argument in arguments {
            match argument {
                GenericArgument::Type(ty) => flags = flags.union(Self::of_type(ty)),
                GenericArgument::Const(constant) => {
                    flags = flags.union(Self::of_const_argument(constant));
                }
            }
        }
        flags
    }

    fn of_const_argument(constant: &ConstArgument) -> Self {
        match constant {
            ConstArgument::Parameter(_) => Self::HAS_CONST_PARAM,
            ConstArgument::Value { .. } | ConstArgument::Built { .. } => Self::EMPTY,
        }
    }

    fn of_array_length(length: &ArrayLength) -> Self {
        match length {
            ArrayLength::Parameter(_) => Self::HAS_CONST_PARAM,
            ArrayLength::Constant(_) | ArrayLength::Computed(_) => Self::EMPTY,
        }
    }
}
