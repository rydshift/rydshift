//! What the defaults of a trait drop of what its bounds on `Self` and on its type parameters give,
//! as an iterator's item of a trait that extends `Iterator` or is generic over one: each impl's
//! witness drops one, by a requirement of the trait's protocol, and a default reaches it through
//! an enum beside the protocol, as it reaches the drop of `Self`.

use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{StdAssociatedType, Type};

use super::{Projected, ProjectedGlue, projected_bounds, projection};
use crate::SwiftCodegen;
use crate::drops::glues::drops_self;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Statement,
    Type as SwiftType,
};
use crate::witnesses::associated::{associated_drop, bound_member};

/// What the bounds of `trait_item` on `Self` and its type parameters give that its defaults may
/// drop: the position of each bound, the bound, and what it gives.
pub(crate) fn self_projections(trait_item: &Trait) -> Vec<(usize, &TraitRef, StdAssociatedType)> {
    if !drops_self(trait_item) {
        return Vec::new();
    }
    projected_bounds(
        trait_item.generics.bounds.iter(),
        &trait_item.generics.projections,
    )
    .into_iter()
    .filter(|(_, bound, _)| matches!(&bound.self_ty, Type::Parameter(_)))
    .collect()
}

/// What names what the bound at `position` gives as `associated`: `Bound1Item`.
pub(crate) fn given_name(position: usize, associated: StdAssociatedType) -> String {
    format!("{}{}", bound_member(position), associated.as_str())
}

/// The enum beside the protocol `protocol` that drops what the bound at `position` gives.
fn given_glue_name(protocol: &str, position: usize, associated: StdAssociatedType) -> String {
    format!("{protocol}_{}_Glue", given_name(position, associated))
}

/// The type of what the bound at `position` gives, of the witness `witness`: `Witness.Bound1.Item`.
fn given_type(witness: SwiftType, position: usize, associated: StdAssociatedType) -> SwiftType {
    witness
        .member(&bound_member(position), Vec::new())
        .member(associated.as_str(), Vec::new())
}

impl SwiftCodegen<'_> {
    /// The requirements of the protocol of `trait_item` that drop what its bounds on `Self` give.
    pub(crate) fn self_projection_requirements(trait_item: &Trait) -> Vec<Declaration> {
        self_projections(trait_item)
            .into_iter()
            .map(|(position, _, associated)| {
                Declaration::Function(SwiftFunction {
                    name: associated_drop(&given_name(position, associated)),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        escaping: true,
                        label: None,
                        name: "param0".to_owned(),
                        ty: SwiftType::named(&bound_member(position), &[])
                            .member(associated.as_str(), Vec::new()),
                        inout: false,
                    }],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: None,
                })
            })
            .collect()
    }

    /// The enums beside the protocol `protocol` of `trait_item` that drop what its bounds on
    /// `Self` give, each by its witness's requirement.
    pub(crate) fn self_projection_glues(protocol: &str, trait_item: &Trait) -> Vec<Declaration> {
        self_projections(trait_item)
            .into_iter()
            .map(|(position, _, associated)| {
                let witness = SwiftType::named("Witness", &[]);
                let value = given_type(witness.clone(), position, associated);
                Declaration::Witness {
                    name: given_glue_name(protocol, position, associated),
                    generics: vec![Generic {
                        name: "Witness".to_owned(),
                        conforms: Some(SwiftType::named(protocol, &[])),
                    }],
                    conforms: vec![Runtime::DropGlue.ty(Vec::new())],
                    requirements: Vec::new(),
                    members: vec![
                        Declaration::TypeAlias {
                            name: "Value".to_owned(),
                            ty: value.clone(),
                        },
                        Declaration::Function(SwiftFunction {
                            name: "drop".to_owned(),
                            is_static: true,
                            generics: Vec::new(),
                            params: vec![Param {
                                escaping: true,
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
                                    .member(&associated_drop(&given_name(position, associated)))
                                    .call(vec![Expression::name("value")])
                                    .tried(),
                            )]),
                        }),
                    ],
                }
            })
            .collect()
    }

    /// What a default of `trait_item` holds of the glue of what its bounds on `Self` give: the
    /// enum beside the protocol, of `Self`.
    pub(crate) fn default_projected(&self, trait_item: &Trait) -> Vec<Projected> {
        let Some(mut path) = self
            .context
            .index
            .path(self.context.krate, trait_item.symbol)
        else {
            return Vec::new();
        };
        let Some(protocol) = path.pop() else {
            return Vec::new();
        };
        self_projections(trait_item)
            .into_iter()
            .map(|(position, bound, associated)| {
                let mut glue = path.clone();
                glue.push(given_glue_name(&protocol, position, associated));
                Projected {
                    projection: projection(bound, associated),
                    glue: ProjectedGlue::Held(SwiftType::Named {
                        path: glue,
                        arguments: vec![SwiftType::Conforming],
                    }),
                }
            })
            .collect()
    }

    /// The members of the witness of `implementation`, an impl of `trait_item`, that drop what
    /// the trait's bounds on `Self` give, of the impl's type.
    pub(crate) fn self_projection_drops(
        &self,
        implementation: &Impl,
        trait_item: &Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut members = Vec::new();
        for (position, bound, associated) in self_projections(trait_item) {
            let Some(given) = implementation
                .trait_ref
                .as_ref()
                .and_then(|implemented| self.instantiated_trait_ref(implemented, bound))
            else {
                self.error(
                    place,
                    "rydshift: an impl of a trait's bounds without the trait it is of",
                );
                return None;
            };
            let given = projection(&given, associated);
            members.push(Declaration::Function(SwiftFunction {
                name: associated_drop(&given_name(position, associated)),
                is_static: true,
                generics: Vec::new(),
                params: vec![Param {
                    escaping: true,
                    label: None,
                    name: "value".to_owned(),
                    ty: self.swift_type(&given, Some(place))?,
                    inout: false,
                }],
                throws: Some(panics()),
                output: SwiftType::unit(),
                requirements: Vec::new(),
                body: Some(self.drop_value(&given, Expression::name("value"), place)?),
            }));
        }
        Some(members)
    }
}
