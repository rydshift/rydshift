//! What a function value takes and gives, and the runtime's `Owning` of a function of those.

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// What a value of `ty` takes and gives, where it is a function value or a box of or a
    /// reference to one, as Rust's impls of the function traits for each reach the function.
    pub(crate) fn called_signature(&self, ty: &Type) -> Option<(Tys, Type)> {
        match ty {
            Type::Std(StdType::Box, held) => {
                held.first().and_then(|inner| self.called_signature(inner))
            }
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                self.called_signature(pointee)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Function { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.callable_signature(ty),
        }
    }

    /// The runtime's `Owning` of a function value of `ty`, which takes the locations a call
    /// reports where `ty` does.
    pub(in crate::generics) fn owned_type(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let Some((params, output)) = self.called_signature(ty) else {
            self.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        if self.takes_locations(ty) {
            self.located_owning_type(&params, &output, span)
        } else {
            self.owning_type(&params, &output, span)
        }
    }

    /// The runtime's `Owning` of a function that takes `params` and gives `output`.
    pub(super) fn owning_type(
        &self,
        params: &[Type],
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.called_by_program(|| {
            let mut parts = Vec::new();
            for param in params {
                parts.push(self.swift_type(param, Some(span))?);
            }
            parts.push(self.swift_type(output, Some(span))?);
            Some(Runtime::Owning.ty(parts))
        })
    }

    /// The runtime's `Owning` of a function that takes `params` and the two locations a call
    /// reports, and gives `output`: generic code's of a callable it takes as a function.
    pub(in crate::generics) fn located_owning_type(
        &self,
        params: &[Type],
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(Runtime::Owning.ty(self.located_parts(params, output, span)?))
    }

    /// What the runtime's `Owning` of such a function, and its glue, are generic at: `params`,
    /// the two locations, then `output`.
    pub(crate) fn located_parts(
        &self,
        params: &[Type],
        output: &Type,
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        self.called_by_program(|| {
            let mut parts = Vec::new();
            for param in params {
                parts.push(self.swift_type(param, Some(span))?);
            }
            parts.push(Runtime::Location.ty(Vec::new()));
            parts.push(Runtime::Location.ty(Vec::new()));
            parts.push(self.swift_type(output, Some(span))?);
            Some(parts)
        })
    }
}
