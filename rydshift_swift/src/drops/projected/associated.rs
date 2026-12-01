//! Glue for what a bound on a user trait's associated type gives. The trait protocol requires
//! each impl witness to drop it, and an enum beside the protocol exposes that drop as `DropGlue`.

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type as IrType};

use super::dropped_by_witness;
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
        // A type generic over parameters of its own has no witness of its bounds of the
        // protocol's: generic code holds its values as `Any`, whose bounds' witnesses and glue
        // its erased requirements give (`items/traits/erased_associated`).
        for declaration in trait_item
            .associated_types
            .iter()
            .filter(|declaration| !declaration.has_own_generics)
        {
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
        // A type generic over parameters of its own has no witness of its bounds of the
        // protocol's: generic code holds its values as `Any`, whose bounds' witnesses and glue
        // its erased requirements give (`items/traits/erased_associated`).
        for declaration in trait_item
            .associated_types
            .iter()
            .filter(|declaration| !declaration.has_own_generics)
        {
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
        // A type generic over parameters of its own has no witness of its bounds of the
        // protocol's: generic code holds its values as `Any`, whose bounds' witnesses and glue
        // its erased requirements give (`items/traits/erased_associated`).
        for declaration in trait_item
            .associated_types
            .iter()
            .filter(|declaration| !declaration.has_own_generics)
        {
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
        associated: &AssociatedTypeId,
        bound_index: usize,
        given: StdAssociatedType,
        span: SpanId,
    ) -> Option<Type> {
        let TraitId::User(symbol) = source.trait_ref.trait_id else {
            return None;
        };
        // What the declaration fixes the bound's type at has the glue of that type, and no enum
        // of the protocol's (`associated_projection_glues`, which expands the bound).
        let fixed = self
            .context
            .index
            .trait_item(symbol)
            .and_then(|trait_item| {
                trait_item
                    .associated_types
                    .iter()
                    .find(|declaration| declaration.id == *associated)
            })
            .and_then(|declaration| {
                let bound = declaration.bounds.get(bound_index)?;
                declaration.projections.iter().find_map(|equality| {
                    let IrType::Projection {
                        trait_ref,
                        associated: projected,
                    } = &equality.projection
                    else {
                        return None;
                    };
                    (*projected == AssociatedTypeId::Std(given)
                        && trait_ref.trait_id == bound.trait_id
                        && trait_ref.self_ty == bound.self_ty)
                        .then(|| equality.value.clone())
                })
            });
        if let Some(fixed) = fixed {
            return self.drop_glue_type(&fixed, span);
        }
        self.declared_glue_type(
            source.trait_ref.trait_id,
            self.witness_type(source, span)?,
            associated,
            bound_index,
            given,
            span,
        )
    }

    /// The enum beside the protocol of `trait_id` that drops what the bound at `bound_index` of
    /// its `associated` gives as `given`, of `witness`.
    fn declared_glue_type(
        &self,
        trait_id: TraitId,
        witness: Type,
        associated: &AssociatedTypeId,
        bound_index: usize,
        given: StdAssociatedType,
        span: SpanId,
    ) -> Option<Type> {
        let TraitId::User(symbol) = trait_id else {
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
            arguments: vec![witness],
        })
    }
}

/// What a bound an associated type declares gives that the trait's protocol asks each witness to
/// drop: the drop's name, the type it takes of the witness `witness` of the bound, and the
/// supertraits of the bound's trait the proof of it reaches it through.
pub(crate) struct BoundDrop {
    pub(crate) name: String,
    pub(crate) value: Type,
    pub(crate) supertraits: Vec<SupertraitStep>,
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
        supertraits: &[SupertraitStep],
        place: SpanId,
    ) -> Option<&'proof Proof> {
        let mut selected = proof;
        for supertrait in supertraits {
            // A trait object's impl of a supertrait is its vtable's too.
            if let ProofSource::Vtable { .. } = selected.source {
                break;
            }
            let Some(inherited) = supertrait.proof_of(&selected.supertraits) else {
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

impl SwiftCodegen<'_> {
    /// Where `trait_ref` is a bound an associated type of a trait of the crate's declares, or a
    /// supertrait of one, and the trait's protocol drops what it gives as `given`: what names the
    /// trait's witness, the associated type, and the bound's place.
    pub(crate) fn declared_bound(
        &self,
        trait_ref: &TraitRef,
        given: StdAssociatedType,
    ) -> Option<DeclaredBound> {
        let IrType::Projection {
            trait_ref: inner,
            associated,
        } = &trait_ref.self_ty
        else {
            return None;
        };
        let TraitId::User(_) = inner.trait_id else {
            return None;
        };
        let declaration = self.associated_declaration(inner.trait_id, associated)?;
        let position = declaration
            .bounds
            .iter()
            .enumerate()
            .position(|(position, bound)| {
                self.expanded_bound(position, bound, &declaration.projections)
                    .iter()
                    .any(|projected| {
                        projected.associated == given
                            && projected.trait_ref.trait_id == trait_ref.trait_id
                            && projected.trait_ref.arguments == trait_ref.arguments
                    })
            })?;
        // The proof of a value generic code holds as `Any` is the one its impl registered, and
        // any other witness is one in scope.
        let erased = self
            .erased_proofs
            .borrow()
            .iter()
            .find(|(proof, _)| proof.trait_ref == **inner)
            .map(|(proof, _)| proof.clone());
        let source = match erased {
            Some(proof) => DeclaredSource::Erased(Box::new(proof)),
            None if !declaration.has_own_generics
                && !dropped_by_witness(trait_ref.trait_id, given)
                && self.witness_in_scope(inner) =>
            {
                DeclaredSource::Scoped((**inner).clone())
            }
            None => return None,
        };
        Some(DeclaredBound {
            source,
            associated: associated.clone(),
            position,
        })
    }

    /// The glue of what `trait_ref`, such a bound, gives as `given`.
    pub(crate) fn declared_bound_glue(
        &self,
        trait_ref: &TraitRef,
        given: StdAssociatedType,
        span: SpanId,
    ) -> Option<Option<Type>> {
        let Some(declared) = self.declared_bound(trait_ref, given) else {
            return Some(None);
        };
        let (trait_id, witness) = match &declared.source {
            DeclaredSource::Erased(proof) => {
                (proof.trait_ref.trait_id, self.witness_type(proof, span)?)
            }
            DeclaredSource::Scoped(inner) => {
                (inner.trait_id, self.projection_witness_type(inner, span)?)
            }
        };
        Some(Some(self.declared_glue_type(
            trait_id,
            witness,
            &declared.associated,
            declared.position,
            given,
            span,
        )?))
    }
}

/// A bound an associated type of a trait of the crate's declares, as `declared_bound` finds it.
pub(crate) struct DeclaredBound {
    source: DeclaredSource,
    associated: AssociatedTypeId,
    position: usize,
}

/// What names the witness of the trait that declares the associated type.
enum DeclaredSource {
    /// The proof the impl of a value generic code holds as `Any` registered.
    Erased(Box<Proof>),
    /// The bound whose witness is in scope.
    Scoped(TraitRef),
}
