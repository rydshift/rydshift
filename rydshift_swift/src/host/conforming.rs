//! What conforms to a protocol of Swift's for a value of a type of the crate's, where the type
//! alone says which impl of the crate's does: the value itself, or the box nested in the impl's
//! witness.

use rydshift_ir::host::swift::SwiftPath;
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::direct::DROPPING;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::items::projected::instantiates;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression, Type as SwiftType};

/// What conforms for a value of a type of the crate's.
pub(super) enum Conforming<'ir> {
    Itself,
    /// The box its impl's witness nests, made of the value.
    Box(&'ir Impl, SwiftType),
}

impl<'ir> Lowering<'ir, '_> {
    /// The box `boxed` of `implementation`, made of `value`, of `ty`.
    pub(super) fn boxed_conformer(
        &mut self,
        implementation: &'ir Impl,
        boxed: SwiftType,
        value: Expression,
        ty: &Type,
        span: SpanId,
    ) -> Option<Expression> {
        let mut handed = vec![Argument { label: None, value }];
        if self.module.box_handed_drop(implementation) {
            let held = self.fresh("held");
            handed.push(Argument {
                label: Some(DROPPING.to_owned()),
                value: Expression::Closure {
                    params: vec![(held.clone(), self.ty(ty, span)?)],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: self.module.drop_value(ty, Expression::Name(held), span)?,
                },
            });
        }
        Some(Expression::TypeName(boxed).call_with(handed))
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// What conforms to `protocol` for a value of `ty`, a type of the crate's.
    pub(super) fn conformer(
        &self,
        protocol: &SwiftPath,
        ty: &Type,
        span: Option<SpanId>,
    ) -> Option<Conforming<'ir>> {
        let Some((implementation, arguments)) = self.conforming(protocol, ty) else {
            return Some(Conforming::Itself);
        };
        if !self.boxes_direct_conformer(implementation) {
            return self.conforms_as_held(implementation, &arguments, span);
        }
        // Its witness is named at the impl's type arguments alone where no bound is witnessed.
        if implementation
            .generics
            .bounds
            .iter()
            .any(|bound| self.witnessed(bound))
        {
            return self.unmade(
                span,
                "rydshift: content of a type that conforms under a bound by a trait of Rust's, whose impl a builder is not handed",
            );
        }
        let Some(path) = self
            .context
            .index
            .witness(self.context.krate, implementation.symbol)
        else {
            return self.unmade(span, "rydshift: a trait impl the crate does not have");
        };
        let mut named = Vec::new();
        for (_, argument) in &arguments {
            named.push(self.swift_type(argument, span)?);
        }
        Some(Conforming::Box(
            implementation,
            SwiftType::Named {
                path,
                arguments: named,
            }
            .member("Box", Vec::new()),
        ))
    }

    /// The crate's impl by which `ty` conforms to `protocol`, and each of the impl's type
    /// parameters with the type it is there.
    fn conforming(
        &self,
        protocol: &SwiftPath,
        ty: &Type,
    ) -> Option<(&'ir Impl, Vec<(Type, Type)>)> {
        self.context.index.impls().find_map(|implementation| {
            let trait_ref = implementation.trait_ref.as_ref()?;
            if self.direct_protocol(trait_ref.trait_id) != Some(protocol) {
                return None;
            }
            let wanted: Vec<Type> = implementation
                .generics
                .params
                .iter()
                .map(|param| Type::Parameter(param.id.clone()))
                .collect();
            let mut found = vec![None; wanted.len()];
            if !instantiates(&implementation.self_ty, ty, &wanted, &mut found) {
                return None;
            }
            // A const parameter is found as no type.
            let arguments = wanted
                .into_iter()
                .zip(found)
                .filter_map(|(parameter, found)| Some((parameter, found?)))
                .collect();
            Some((implementation, arguments))
        })
    }

    /// A value that conforms itself, where what its impl's parameters are conforms itself too: an
    /// extension's conformance holds where what bounds it does, of what the value holds as Rust
    /// holds it.
    fn conforms_as_held(
        &self,
        implementation: &Impl,
        arguments: &[(Type, Type)],
        span: Option<SpanId>,
    ) -> Option<Conforming<'ir>> {
        for (parameter, argument) in arguments {
            for bound in &implementation.generics.bounds {
                if bound.self_ty == *parameter
                    && let Some(builder) = self.builder_of(bound.trait_id)
                    && self.reshaped(argument, builder, span)?
                {
                    return self.unmade(
                        span,
                        "rydshift: a value conforms here for what it holds, which conforms only as its builder or its own impl makes it",
                    );
                }
            }
        }
        Some(Conforming::Itself)
    }

    fn unmade<T>(&self, span: Option<SpanId>, message: &str) -> Option<T> {
        self.error_at(span, message);
        None
    }
}
