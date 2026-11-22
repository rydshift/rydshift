//! The requirement of a crossed conformer for a method with bounds of its own on the trait's
//! parameters (`declaration/bounded.rs`). It is handed the witnesses of those bounds, and the glue
//! of what they give, at the side's members, while the original's takes them at its own: the
//! conformer is generic at those too, each a slot the crossing site writes from the proofs of the
//! method's bounds at the object (`generics/crossed/objects.rs`), tied to the original's members
//! as the requirement ties its own to the side's. Where a bound does not hold at the object, the
//! method's entry in the vtable is vacant and nothing calls it. A conformer whose methods adapt
//! hands the original's instead an adapter of each witness its own caller hands it, at the
//! original's members (`forwarded/adapters/`).

use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::method::Met;
use super::{Bounded, Declared, Slot, SlotKind, original, original_name};
use crate::SwiftCodegen;
use crate::drops::projected::ProjectedGlue;
use crate::generics::witness_parameter;
use crate::items::objects::shape::{ObjectShape, fixing};
use crate::items::recasters::{Members, RuntimeRecaster, recast_sides};
use crate::swift::{
    Expression, Function as SwiftFunction, Generic, Literal, Relation, Requirement, Statement,
    Type as SwiftType,
};

/// The generic parameter of a recasting crossed conformer that makes the member `name` the
/// original's.
pub(crate) fn recaster_name(name: &str) -> String {
    format!("Recaster_{name}")
}

impl Bounded {
    /// What the names of the adapters of the conformer of the trait `symbol` begin with: the
    /// conformer of a trait whose methods adapt one way is its only one.
    pub(super) fn adapter_prefix(&self, symbol: SymbolId) -> String {
        match self {
            Bounded::Recast => format!("_CrossedRecast{}", symbol.index),
            Bounded::Slotted(_) | Bounded::Adapted => format!("_CrossedAdapted{}", symbol.index),
        }
    }
}

impl Declared {
    /// A recasting conformer's recaster of each member of `shape`, which it is generic at after
    /// the members, tied to the member and to its original's.
    pub(super) fn recaster_generics(&mut self, shape: &ObjectShape<'_>) {
        if !matches!(self.bounded, Bounded::Recast) {
            return;
        }
        for associated in &shape.associated {
            let recaster = recaster_name(&associated.name);
            let (held, target) = recast_sides(&recaster);
            self.slot_generics.push(Generic {
                name: recaster,
                conforms: Some(RuntimeRecaster::Protocol.ty(Vec::new())),
            });
            for (side, member) in [
                (held, associated.name.clone()),
                (target, original_name(&associated.name)),
            ] {
                self.slot_requirements.push(Requirement {
                    left: side,
                    relation: Relation::Same,
                    right: SwiftType::named(&member, &[]),
                });
            }
        }
    }

    /// The recaster the conformer is generic at of each pair of a member and its original's.
    pub(super) fn recaster_pairs(&self) -> Vec<(SwiftType, SwiftType, SwiftType)> {
        self.renames
            .iter()
            .map(|(member, original)| {
                (
                    SwiftType::named(member, &[]),
                    SwiftType::named(original, &[]),
                    SwiftType::named(&recaster_name(member), &[]),
                )
            })
            .collect()
    }
}

/// What a struct's generic standing for the requirement `requirement`'s own `generic` at the
/// original's members is named.
fn slot_name(requirement: &str, generic: &str) -> String {
    format!("Original_{requirement}_{generic}")
}

/// Whether `requirement` names the type `name`.
fn names(requirement: &Requirement, renames: &[(String, String)]) -> bool {
    requirement.left.renamed(renames) != requirement.left
        || requirement.right.renamed(renames) != requirement.right
}

impl<'ir> SwiftCodegen<'ir> {
    /// `requirement`, the object protocol's of `met`'s method, met by the original's handed, for
    /// each witness and glue it is handed that its where-clause ties to a member, the conformer's
    /// slot or an adapter of it, as `declared` says, and what it takes and gives crossed as any
    /// method's are.
    pub(super) fn crossed_bounded(
        &self,
        met: &Met<'_, 'ir>,
        requirement: SwiftFunction,
        declared: &mut Declared,
    ) -> Option<SwiftFunction> {
        let handed = match &declared.bounded {
            Bounded::Adapted | Bounded::Recast => self.adapters(met, &requirement, declared)?,
            Bounded::Slotted(vacant) if vacant.contains(&met.method.method.symbol) => {
                return Some(SwiftFunction {
                    body: Some(vec![Statement::Expression(
                        Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                            Literal::String(
                                "a method of a trait object whose bounds do not hold at it"
                                    .to_owned(),
                            ),
                        )]),
                    )]),
                    ..requirement
                });
            }
            Bounded::Slotted(_) => self.slotted(met, &requirement, declared)?,
        };
        let mut body = Vec::new();
        let mut arguments = Vec::new();
        for parameter in &requirement.params {
            let instead = handed.iter().find(|(name, _)| *name == parameter.name);
            let position = parameter
                .name
                .strip_prefix("param")
                .and_then(|digits| digits.parse::<usize>().ok());
            arguments.push(match (instead, position) {
                (Some((_, instead)), _) => instead.clone(),
                (None, Some(position)) => {
                    self.crossed_argument(met, parameter, (position, position), declared, &mut body)
                }
                (None, None) if parameter.inout => {
                    Expression::InOut(Box::new(Expression::name(&parameter.name)))
                }
                (None, None) => Expression::name(&parameter.name),
            });
        }
        let called = original().member(met.requirement).call(arguments).tried();
        body.push(Statement::Return(Some(self.crossed_output(
            met,
            called,
            &requirement.output,
            declared,
        ))));
        Some(SwiftFunction {
            body: Some(body),
            ..requirement
        })
    }

    /// The slot the original's is handed in place of each parameter of `requirement` that is a
    /// witness or glue tied to a member, by the parameter's name, each slot declared with what
    /// ties it to the original's members.
    fn slotted(
        &self,
        met: &Met<'_, 'ir>,
        requirement: &SwiftFunction,
        declared: &mut Declared,
    ) -> Option<Vec<(String, Expression)>> {
        let slotted = self.slots(met, requirement, declared)?;
        let mut renames = declared.renames.clone();
        renames.extend(slotted.iter().cloned());
        for bound in &requirement.requirements {
            if names(bound, &slotted) {
                declared.slot_requirements.push(Requirement {
                    left: bound.left.renamed(&renames),
                    relation: bound.relation.clone(),
                    right: bound.right.renamed(&renames),
                });
            }
        }
        Some(
            requirement
                .params
                .iter()
                .filter_map(|parameter| {
                    slotted
                        .iter()
                        .find(|(generic, _)| {
                            parameter.ty
                                == SwiftType::Metatype(Box::new(SwiftType::named(generic, &[])))
                        })
                        .map(|(_, slot)| {
                            (
                                parameter.name.clone(),
                                Expression::Metatype(SwiftType::named(slot, &[])),
                            )
                        })
                })
                .collect(),
        )
    }

    /// The adapter at the original's members the original's is handed in place of each parameter
    /// of `requirement` that is a witness or glue tied to a member, by the parameter's name, each
    /// declared beside the conformer.
    fn adapters(
        &self,
        met: &Met<'_, 'ir>,
        requirement: &SwiftFunction,
        declared: &mut Declared,
    ) -> Option<Vec<(String, Expression)>> {
        let span = declared.span;
        let mut traits = Vec::new();
        for bound in &met.method.method.generics.bounds {
            if self.witnessed(bound) {
                traits.push((self.witness_protocol(bound.trait_id, span)?, bound.trait_id));
            }
        }
        let prefix = format!("{}_{}", declared.adapter_prefix, met.requirement);
        let adapted = if matches!(declared.bounded, Bounded::Recast) {
            // A type of the crate's that holds a member is made by its own recaster, declared
            // beside the conformer.
            let pairs = declared.recaster_pairs();
            let members = Members { pairs: &pairs };
            let (adapted, types) =
                self.with_crate_recasters(&prefix, span, &members, |recasting| {
                    self.adapted_requirement(
                        requirement,
                        &prefix,
                        &declared.renames,
                        &traits,
                        Some(recasting),
                        span,
                    )
                })?;
            declared.adapters.extend(types);
            adapted
        } else {
            self.adapted_requirement(requirement, &prefix, &declared.renames, &traits, None, span)?
        };
        declared.adapters.extend(adapted.declared);
        Some(adapted.handed)
    }

    /// The generics of `requirement` its own requirements tie to a member of the object, or to
    /// another such generic, each with the struct's generic that stands for it at the original's
    /// members, which the conformer declares with the slot the crossing site writes it from.
    fn slots(
        &self,
        met: &Met<'_, 'ir>,
        requirement: &SwiftFunction,
        declared: &mut Declared,
    ) -> Option<Vec<(String, String)>> {
        let mut slotted: Vec<(String, String)> = Vec::new();
        loop {
            let tied: Vec<&Generic> = requirement
                .generics
                .iter()
                .filter(|generic| !slotted.iter().any(|(held, _)| *held == generic.name))
                .filter(|generic| {
                    let own = [(generic.name.clone(), String::new())];
                    let mut others = declared.renames.clone();
                    others.extend(slotted.iter().cloned());
                    requirement
                        .requirements
                        .iter()
                        .any(|bound| names(bound, &own) && names(bound, &others))
                })
                .collect();
            if tied.is_empty() {
                break;
            }
            for generic in tied {
                let kind = self.slot_kind(met, &generic.name, declared.span)?;
                let name = slot_name(met.requirement, &generic.name);
                declared.slot_generics.push(Generic {
                    name: name.clone(),
                    conforms: generic.conforms.clone(),
                });
                declared.slots.push(Slot {
                    method: met.method.method.symbol,
                    kind,
                });
                slotted.push((generic.name.clone(), name));
            }
        }
        Some(slotted)
    }

    /// What the requirement's own generic `generic` stands for: the witness of a bound of the
    /// method's own, or the glue of what one gives.
    fn slot_kind(&self, met: &Met<'_, 'ir>, generic: &str, span: SpanId) -> Option<SlotKind> {
        let trait_item = self.context.index.trait_item(met.shape.symbol)?;
        let offset = trait_item.generics.bounds.len();
        let own = &met.method.method.generics;
        let fixed = |ty: &Type| fixing(ty, met.shape.symbol, &met.shape.associated, met.opened);
        if let Some((position, bound)) =
            own.bounds.iter().enumerate().find(|(position, _)| {
                witness_parameter(offset.saturating_add(*position)) == generic
            })
        {
            return Some(SlotKind::Witness {
                position,
                bound: TraitRef {
                    trait_id: bound.trait_id,
                    self_ty: fixed(&bound.self_ty),
                    arguments: bound
                        .arguments
                        .iter()
                        .map(|argument| argument.map_type(fixed))
                        .collect(),
                },
            });
        }
        let glues = self.own_projected_drops(offset, own);
        if let Some((index, projected)) = glues.iter().enumerate().find(|(_, projected)| {
            matches!(&projected.glue, ProjectedGlue::Handed { glue, .. } if glue == generic)
        }) {
            return Some(SlotKind::Glue {
                index,
                projection: fixed(&projected.projection),
            });
        }
        self.error(
            span,
            "rydshift: a requirement's generic tied to a member of a crossed object that is neither the witness of a bound nor the glue of what one gives",
        );
        None
    }
}
