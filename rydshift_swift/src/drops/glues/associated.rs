//! Witness-backed glue for a trait's `Self`, parameters, and associated types.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::AssociatedTypeId;

use super::{HeldGlue, VALUE, drops_parameter, drops_self};
use crate::SwiftCodegen;
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Statement,
    Type as SwiftType,
};
use crate::types::parameter;
use crate::witnesses::associated::associated_drop;

/// The enum beside a protocol that drops values of its associated type `associated`.
fn associated_glue_name(protocol: &str, associated: &str) -> String {
    format!("{protocol}_{associated}_Glue")
}

impl SwiftCodegen<'_> {
    /// The enum beside a protocol that drops its associated type through a witness.
    pub(crate) fn associated_glue_declaration(protocol: &str, associated: &str) -> Declaration {
        Self::default_associated_glue_declaration(
            protocol,
            associated,
            associated_glue_name(protocol, associated),
        )
    }

    /// The glue type for a projection of a user trait, through the bound witness in scope.
    pub(super) fn associated_glue_type(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let TraitId::User(symbol) = trait_ref.trait_id else {
            return Some(None);
        };
        let Some(name) = self.associated_name(associated) else {
            return Some(None);
        };
        let Some(mut path) = self.context.index.path(self.context.krate, symbol) else {
            return Some(None);
        };
        let Some(protocol) = path.pop() else {
            return Some(None);
        };
        let witness = self.projection_witness_type(trait_ref, span)?;
        path.push(associated_glue_name(&protocol, &name));
        Some(Some(SwiftType::Named {
            path,
            arguments: vec![witness],
        }))
    }

    fn default_associated_glue_declaration(
        protocol: &str,
        associated: &str,
        name: String,
    ) -> Declaration {
        let witness = SwiftType::named("Witness", &[]);
        let value = witness.clone().member(associated, Vec::new());
        Declaration::Witness {
            name,
            generics: vec![Generic {
                name: "Witness".to_owned(),
                conforms: Some(SwiftType::named(protocol, &[])),
            }],
            conforms: vec![Runtime::DropGlue.ty(Vec::new())],
            requirements: Vec::new(),
            members: vec![
                Declaration::TypeAlias {
                    name: VALUE.to_owned(),
                    ty: value.clone(),
                },
                Declaration::Function(SwiftFunction {
                    name: "drop".to_owned(),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        label: None,
                        name: "value".to_owned(),
                        ty: value,
                        inout: false,
                    }],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: Some(vec![Statement::Expression(
                        Expression::TypeName(witness)
                            .member(&associated_drop(associated))
                            .call(vec![Expression::name("value")])
                            .tried(),
                    )]),
                }),
            ],
        }
    }
}
