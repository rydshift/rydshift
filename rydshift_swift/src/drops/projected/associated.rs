//! Glue for what a bound on a user trait's associated type gives. The trait protocol requires
//! each impl witness to drop it, and an enum beside the protocol exposes that drop as `DropGlue`.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::StdAssociatedType;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Expression, Function, Generic, Param, Statement, Type};
use crate::witnesses::associated::{associated_bound_member, associated_drop};

fn value_name(name: &str, position: usize, associated: StdAssociatedType) -> String {
    format!("{name}Bound{position}{}", associated.as_str())
}

fn glue_name(protocol: &str, name: &str, position: usize, associated: StdAssociatedType) -> String {
    format!("{protocol}_{}_Glue", value_name(name, position, associated))
}

impl SwiftCodegen<'_> {
    /// Protocol requirements that drop what bounds on associated types give.
    pub(crate) fn associated_projection_requirements(
        &self,
        trait_item: &Trait,
        place: SpanId,
    ) -> Vec<Declaration> {
        let mut requirements = Vec::new();
        for declaration in &trait_item.associated_types {
            let Some(name) = self.associated_name(&declaration.id) else {
                continue;
            };
            for (position, bound) in declaration.bounds.iter().enumerate() {
                let witness = Type::named(&associated_bound_member(&name, position), &[]);
                for dropped in self.associated_bound_drops(
                    &name,
                    position,
                    bound,
                    &declaration.projections,
                    &witness,
                    place,
                ) {
                    let value = dropped.value;
                    requirements.push(Declaration::Function(Function {
                        name: associated_drop(&dropped.name),
                        is_static: true,
                        generics: Vec::new(),
                        params: vec![Param {
                            escaping: true,
                            label: None,
                            name: "param0".to_owned(),
                            ty: value,
                            inout: false,
                        }],
                        throws: Some(panics()),
                        output: Type::unit(),
                        requirements: Vec::new(),
                        body: None,
                    }));
                }
            }
        }
        requirements
    }

    /// Drop-glue enums beside the protocol for its associated-type projections.
    pub(crate) fn associated_projection_glues(
        &self,
        protocol: &str,
        trait_item: &Trait,
        place: SpanId,
    ) -> Vec<Declaration> {
        let mut glues = Vec::new();
        for declaration in &trait_item.associated_types {
            let Some(name) = self.associated_name(&declaration.id) else {
                continue;
            };
            for (position, bound) in declaration.bounds.iter().enumerate() {
                for projected in self.expanded_bound(position, bound, &declaration.projections) {
                    let witness = Type::named("Witness", &[]);
                    let bounded = witness
                        .clone()
                        .member(&associated_bound_member(&name, position), Vec::new());
                    let Some(bounded) = self.through_supertraits(
                        bounded,
                        bound.trait_id,
                        &projected.supertraits,
                        place,
                    ) else {
                        continue;
                    };
                    let value = bounded.member(projected.associated.as_str(), Vec::new());
                    let dropped = value_name(&name, position, projected.associated);
                    glues.push(Declaration::Witness {
                        name: glue_name(protocol, &name, position, projected.associated),
                        generics: vec![Generic {
                            name: "Witness".to_owned(),
                            conforms: Some(Type::named(protocol, &[])),
                        }],
                        conforms: vec![Runtime::DropGlue.ty(Vec::new())],
                        requirements: Vec::new(),
                        members: vec![
                            Declaration::TypeAlias {
                                name: "Value".to_owned(),
                                ty: value.clone(),
                            },
                            Declaration::Function(Function {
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
                                output: Type::unit(),
                                requirements: Vec::new(),
                                body: Some(vec![Statement::Expression(
                                    Expression::TypeName(witness)
                                        .member(&associated_drop(&dropped))
                                        .call(vec![Expression::name("value")])
                                        .tried(),
                                )]),
                            }),
                        ],
                    });
                }
            }
        }
        glues
    }

    /// Witness members that implement the associated-projection drop requirements.
    pub(crate) fn associated_projection_drops(
        &self,
        implementation: &Impl,
        trait_item: &Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut drops = Vec::new();
        for declaration in &trait_item.associated_types {
            let Some(name) = self.associated_name(&declaration.id) else {
                continue;
            };
            let Some(value) = implementation
                .associated_types
                .iter()
                .find(|value| value.id == declaration.id)
            else {
                continue;
            };
            for (position, bound) in declaration.bounds.iter().enumerate() {
                let Some(proof) = value.proofs.get(position) else {
                    self.error(
                        place,
                        "rydshift: a trait impl without the proof of a bound its associated type declares",
                    );
                    return None;
                };
                for projected in self.expanded_bound(position, bound, &declaration.projections) {
                    let selected =
                        self.proof_through_supertraits(proof, &projected.supertraits, place)?;
                    let ty = self.given_type(selected, projected.associated, place)?;
                    drops.push(self.associated_drop_function(
                        &value_name(&name, position, projected.associated),
                        &ty,
                        place,
                    )?);
                }
            }
        }
        Some(drops)
    }

    /// The generated glue type for what an associated-type bound proof gives.
    pub(crate) fn associated_projection_glue_type(
        &self,
        source: &Proof,
        associated: &rydshift_ir::types::AssociatedTypeId,
        bound_index: usize,
        given: StdAssociatedType,
        span: SpanId,
    ) -> Option<Type> {
        let TraitId::User(symbol) = source.trait_ref.trait_id else {
            return None;
        };
        let Some(name) = self.associated_name(associated) else {
            self.error(
                span,
                "rydshift: an associated type the symbol table does not name",
            );
            return None;
        };
        let Some(mut path) = self.context.index.path(self.context.krate, symbol) else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        let Some(protocol) = path.pop() else {
            self.error(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        path.push(glue_name(&protocol, &name, bound_index, given));
        Some(Type::Named {
            path,
            arguments: vec![self.witness_type(source, span)?],
        })
    }
}

/// What a bound an associated type declares gives that the trait's protocol asks each witness to
/// drop: the drop's name, the type it takes of the witness `witness` of the bound, and the
/// supertraits of the bound's trait the proof of it reaches it through.
pub(crate) struct BoundDrop {
    pub(crate) name: String,
    pub(crate) value: Type,
    pub(crate) supertraits: Vec<TraitId>,
    pub(crate) associated: StdAssociatedType,
}

impl SwiftCodegen<'_> {
    /// The drops of what the bound at `position` of the associated type `name`, declared with
    /// `projections`, gives, as `associated_projection_requirements` asks for them, of the bound's
    /// witness `witness`.
    pub(crate) fn associated_bound_drops(
        &self,
        name: &str,
        position: usize,
        bound: &rydshift_ir::generics::TraitRef,
        projections: &[rydshift_ir::generics::ProjectionEquality],
        witness: &Type,
        place: SpanId,
    ) -> Vec<BoundDrop> {
        self.expanded_bound(position, bound, projections)
            .into_iter()
            .filter_map(|projected| {
                let value = self
                    .through_supertraits(
                        witness.clone(),
                        bound.trait_id,
                        &projected.supertraits,
                        place,
                    )?
                    .member(projected.associated.as_str(), Vec::new());
                Some(BoundDrop {
                    name: value_name(name, position, projected.associated),
                    value,
                    supertraits: projected.supertraits,
                    associated: projected.associated,
                })
            })
            .collect()
    }

    /// The proof `proof` reaches through `supertraits`, which a vtable's proof is of itself.
    pub(crate) fn proof_through_supertraits<'proof>(
        &self,
        proof: &'proof Proof,
        supertraits: &[TraitId],
        place: SpanId,
    ) -> Option<&'proof Proof> {
        let mut selected = proof;
        for supertrait in supertraits {
            // A trait object's impl of a supertrait is its vtable's too.
            if let ProofSource::Vtable { .. } = selected.source {
                break;
            }
            let Some(inherited) = selected
                .supertraits
                .iter()
                .find(|candidate| candidate.trait_ref.trait_id == *supertrait)
            else {
                self.error(
                    place,
                    "rydshift: a proof without the proof of a supertrait its bound declares",
                );
                return None;
            };
            selected = inherited;
        }
        Some(selected)
    }
}
