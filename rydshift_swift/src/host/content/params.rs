//! The type parameters Swift declares in the place of what conforms to a protocol of the platform's,
//! which a declaration generic at one holds to the protocol: a structure of the platform's at it
//! asks that.

use std::cell::RefCell;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::items::projected::projected_parameter;
use crate::swift::{Relation, Requirement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// What holds `name`, declared in the place of `projection`, to the protocol it conforms to:
    /// nothing where the projection is of Rust's.
    pub(crate) fn content_requirement(
        &self,
        name: &str,
        projection: &Type,
        span: Option<SpanId>,
    ) -> Option<Option<Requirement>> {
        match content_trait(projection) {
            Some(trait_id) => self.conforming(name, trait_id, span).map(Some),
            None => Some(None),
        }
    }

    /// What holds each parameter the witness of `implementation` is generic at in the place of what
    /// conforms, as its type holds it, to its protocol.
    pub(crate) fn projected_content_requirements(
        &self,
        implementation: &Impl,
        span: SpanId,
    ) -> Option<Vec<Requirement>> {
        let mut requirements = Vec::new();
        for (index, projection) in self.witness_projections(implementation).iter().enumerate() {
            requirements.extend(self.content_requirement(
                &projected_parameter(index),
                projection,
                Some(span),
            )?);
        }
        Some(requirements)
    }

    /// What holds each type parameter of `shape` that stands for what conforms, as `named` names
    /// it, to its protocol.
    pub(crate) fn content_requirements(
        &self,
        shape: &Type,
        named: impl Fn(&GenericParamId) -> String,
        span: SpanId,
    ) -> Option<Vec<Requirement>> {
        let found: RefCell<Vec<(GenericParamId, SymbolId)>> = RefCell::default();
        let find = |argument: &Type, trait_id: SymbolId| {
            // What a builder makes of content conforms where each part of it does.
            argument.replaced(&|part| match part {
                Type::Tuple(_) | Type::Std(StdType::Option, _) => None,
                Type::Parameter(param) => {
                    if !found.borrow().iter().any(|(known, _)| known == param) {
                        found.borrow_mut().push((param.clone(), trait_id));
                    }
                    Some(part.clone())
                }
                Type::Host(_)
                | Type::Projection { .. }
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_) => Some(part.clone()),
            });
        };
        shape.replaced(&|part| {
            if let Type::Host(host) = part
                && let HostType::Swift(SwiftHostType::Structure {
                    arguments,
                    conforming,
                    ..
                }) = host.as_ref()
            {
                for (argument, trait_id) in arguments.iter().zip(conforming) {
                    if let Some(trait_id) = trait_id {
                        find(argument, *trait_id);
                    }
                }
            }
            if let Type::Adt(symbol, arguments, _) = part
                && let Some(adt) = self.context.index.adt(*symbol)
            {
                let held = arguments
                    .get(adt.type_argument_count()..)
                    .unwrap_or_default();
                for (argument, projection) in held.iter().zip(&adt.projections) {
                    if let Some(trait_id) = content_trait(projection) {
                        find(argument, trait_id);
                    }
                }
            }
            None
        });
        found
            .into_inner()
            .into_iter()
            .map(|(param, trait_id)| self.conforming(&named(&param), trait_id, Some(span)))
            .collect()
    }

    /// `name: ` the protocol `trait_id` stands for.
    fn conforming(
        &self,
        name: &str,
        trait_id: SymbolId,
        span: Option<SpanId>,
    ) -> Option<Requirement> {
        let Some(conformance) = self.direct_conformance_of(trait_id) else {
            self.error_at(
                span,
                "rydshift: content of a trait that stands for no protocol a type conforms to itself",
            );
            return None;
        };
        self.uses_platform();
        Some(Requirement {
            left: SwiftType::named(name, &[]),
            relation: Relation::Conforms,
            right: self.framework_type(&conformance.protocol, span)?,
        })
    }
}

/// The trait whose protocol `projection` conforms to, where it is what conforms for a value.
fn content_trait(projection: &Type) -> Option<SymbolId> {
    match projection {
        Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(StdAssociatedType::Content),
        } => match trait_ref.trait_id {
            TraitId::User(symbol) => Some(symbol),
            TraitId::Std(_) => None,
        },
        _ => None,
    }
}
