//! The enums beside a trait's protocol that are the glue and the witness of each bound of each of
//! its associated types generic over parameters of their own: each is generic at an impl's
//! witness of the trait and at what the requirement it forwards to is, and is the runtime's erased
//! glue or witness, whose `erased` is what the impl's witness gives. A witness declares each
//! associated type of its protocol as the bound fixes it, a value the type holds `Any`, as is one
//! the bound leaves open, and each witness of a supertrait as the runtime's enum generic at it.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, Generics, ProjectionEquality, TraitRef};
use rydshift_ir::item::{AssociatedTypeDeclaration, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use super::erasures::{Erasure, erasure};
use super::forwarded::{Beside, FORWARDED};
use super::{
    erased_bound_enum, erased_bound_requirement, erased_glue_requirement, erased_item_requirement,
    erased_result, erased_value, item_trait, member_item_glue_name, placed, placed_bound,
};
use crate::SwiftCodegen;
use crate::drops::glues::defaults::member_glue_name;
use crate::generics::{Witnesses, own_bound, witness_parameter};
use crate::runtime::{MODULE, Runtime};
use crate::swift::{Declaration, Expression, Generic, Requirement, Statement, Type as SwiftType};

/// The member of an erased witness or glue that names the impl's.
pub(super) const ERASED: &str = "erased";

/// What an erased enum is: its name, the protocol it conforms to, the protocol of what the impl's
/// witness gives, the requirement that gives it, and its member that names what that gives.
struct Forwarded {
    name: String,
    erased: SwiftType,
    witness_protocol: SwiftType,
    requirement: String,
    member: &'static str,
    /// The runtime's function that reaches, from what the requirement gives, the witness the
    /// member names, where it is not that itself.
    through: Option<&'static str>,
}

impl SwiftCodegen<'_> {
    /// The enums beside the protocol of `trait_item`, named `protocol`, that are the glue and the
    /// witnesses of the bounds of each of its associated types generic over parameters of their
    /// own.
    pub(crate) fn erased_associated_enums(
        &self,
        protocol: &str,
        trait_item: &Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut enums = Vec::new();
        for declaration in &trait_item.associated_types {
            if !declaration.has_own_generics {
                continue;
            }
            let Some(name) = self.associated_name(&declaration.id) else {
                self.error(
                    place,
                    "rydshift: an associated type the symbol table does not name",
                );
                return None;
            };
            let generics = self.erased_generics(&declaration.own_params, &declaration.own_bounds);
            self.with_erased_consts(&[&declaration.own_params], || {
                enums.push(self.erased_scoped(trait_item, &generics, place, |witness| {
                    let forwarded = Forwarded {
                        name: member_glue_name(protocol, &name),
                        erased: Runtime::ErasedGlue.ty(Vec::new()),
                        witness_protocol: Runtime::DropGlue.ty(Vec::new()),
                        requirement: erased_glue_requirement(&name),
                        member: ERASED,
                        through: None,
                    };
                    let witnesses = self.erased_witnesses(&generics, 0, None, place)?;
                    Some(erased_enum(
                        protocol,
                        witness,
                        witnesses,
                        forwarded,
                        Vec::new(),
                    ))
                })?);
                // The glue of the items of an iterator's, which the impl gives.
                for (position, bound) in declaration.bounds.iter().enumerate() {
                    if item_trait(bound.trait_id).is_none() {
                        continue;
                    }
                    enums.push(self.erased_scoped(trait_item, &generics, place, |witness| {
                        let forwarded = Forwarded {
                            name: member_item_glue_name(protocol, &name, position),
                            erased: Runtime::ErasedGlue.ty(Vec::new()),
                            witness_protocol: Runtime::DropGlue.ty(Vec::new()),
                            requirement: erased_item_requirement(&name, position),
                            member: ERASED,
                            through: None,
                        };
                        let witnesses = self.erased_witnesses(&generics, 0, None, place)?;
                        Some(erased_enum(
                            protocol,
                            witness,
                            witnesses,
                            forwarded,
                            Vec::new(),
                        ))
                    })?);
                }
                let iterated =
                    match self.erased_iterated(protocol, &name, declaration, trait_item, place)? {
                        Some((iterated, shared)) => {
                            enums.extend(shared);
                            Some(iterated)
                        }
                        None => None,
                    };
                for (position, bound) in declaration.bounds.iter().enumerate() {
                    let Some(witness_protocol) = self.erased_bound_protocol(bound, place)? else {
                        continue;
                    };
                    let shape = erasure(bound.trait_id);
                    enums.extend(self.erased_scoped(trait_item, &generics, place, |witness| {
                        let witnesses = self.erased_witnesses(
                            &generics,
                            0,
                            Some(&self.erased_required(declaration)),
                            place,
                        )?;
                        let requirement = erased_bound_requirement(&name, position);
                        let name = erased_bound_enum(protocol, &name, position);
                        // A trait of the standard library's has the runtime's erased witness, and one
                        // of the crate's an enum of its own protocol, beside the enums of the
                        // witnesses that protocol names.
                        let (forwarded, members, beside) = match &shape {
                            Some(shape) => (
                                Forwarded {
                                    name,
                                    erased: self.erased_protocol(&witness_protocol, place)?,
                                    witness_protocol,
                                    requirement,
                                    member: ERASED,
                                    through: None,
                                },
                                self.erased_aliases(
                                    declaration,
                                    bound,
                                    shape,
                                    iterated
                                        .as_ref()
                                        .map(|name| scoped_type(name, witness, &witnesses)),
                                    place,
                                )?,
                                Vec::new(),
                            ),
                            None => {
                                let mut generics = vec![Generic {
                                    name: witness.to_owned(),
                                    conforms: Some(SwiftType::named(protocol, &[])),
                                }];
                                generics.extend(witnesses.generics.iter().cloned());
                                let beside = Beside {
                                    name: name.clone(),
                                    generics,
                                    requirements: witnesses.requirements.clone(),
                                    unfixed: None,
                                    through: Vec::new(),
                                };
                                let forwarding = self.forwarded_members(
                                    declaration,
                                    bound,
                                    &witness_protocol,
                                    &beside,
                                    place,
                                )?;
                                (
                                    Forwarded {
                                        name,
                                        erased: witness_protocol.clone(),
                                        witness_protocol,
                                        requirement,
                                        member: FORWARDED,
                                        through: None,
                                    },
                                    forwarding.members,
                                    forwarding.beside,
                                )
                            }
                        };
                        let mut declared = vec![erased_enum(
                            protocol, witness, witnesses, forwarded, members,
                        )];
                        declared.extend(beside);
                        Some(declared)
                    })?);
                }
                Some(())
            })?;
        }
        Some(enums)
    }

    /// The erased iterator every bound of `declaration`, named `name`, by an iterator trait whose
    /// witness names its impl of `Iterator` shares as that impl, where it has such a bound: the
    /// enum of its bound by `Iterator` where it has one, and otherwise one declared for it, which
    /// reaches the impl's through the impl's witness of the first such bound.
    fn erased_iterated(
        &self,
        protocol: &str,
        name: &str,
        declaration: &AssociatedTypeDeclaration,
        trait_item: &Trait,
        place: SpanId,
    ) -> Option<Option<(String, Option<Declaration>)>> {
        let beside = declaration
            .bounds
            .iter()
            .enumerate()
            .find_map(|(position, bound)| {
                let shape = erasure(bound.trait_id)?;
                Some((position, bound, shape.iterated?))
            });
        let Some((position, bound, through)) = beside else {
            return Some(None);
        };
        if let Some(at) = declaration
            .bounds
            .iter()
            .position(|bound| bound.trait_id == TraitId::Std(StdTrait::Iterator))
        {
            return Some(Some((erased_bound_enum(protocol, name, at), None)));
        }
        let generics = self.erased_generics(&declaration.own_params, &declaration.own_bounds);
        let shared = format!("{protocol}_{name}_Iterated");
        let declared = self.erased_scoped(trait_item, &generics, place, |witness| {
            let witnesses = self.erased_witnesses(
                &generics,
                0,
                Some(&self.erased_required(declaration)),
                place,
            )?;
            let item = self
                .erased_fixed(declaration, bound, place)?
                .into_iter()
                .find(|requirement| {
                    requirement.left
                        == SwiftType::Conforming
                            .member("Bound0", Vec::new())
                            .member("Item", Vec::new())
                })
                .map_or_else(erased_value, |requirement| requirement.right);
            let forwarded = Forwarded {
                name: shared.clone(),
                erased: Runtime::ErasedIterator.ty(Vec::new()),
                witness_protocol: Runtime::IteratorWitness.ty(Vec::new()),
                requirement: erased_bound_requirement(name, position),
                member: ERASED,
                through: Some(through),
            };
            let aliases = vec![
                Declaration::TypeAlias {
                    name: "Value".to_owned(),
                    ty: erased_value(),
                },
                Declaration::TypeAlias {
                    name: "Item".to_owned(),
                    ty: item,
                },
            ];
            Some(erased_enum(
                protocol, witness, witnesses, forwarded, aliases,
            ))
        })?;
        Some(Some((shared, Some(declared))))
    }

    /// What the bound `bound` of `declaration` fixes of its witness, `Self` in what it gives: its
    /// own and the projections `declaration` fixes, at the placeholders of the type's own
    /// parameters.
    fn erased_fixed(
        &self,
        declaration: &AssociatedTypeDeclaration,
        bound: &TraitRef,
        place: SpanId,
    ) -> Option<Vec<Requirement>> {
        let own = &declaration.own_params;
        let bound = placed_bound(bound, own);
        let projections: Vec<ProjectionEquality> = declaration
            .projections
            .iter()
            .map(|equality| ProjectionEquality {
                projection: placed(&equality.projection, own),
                value: placed(&equality.value, own),
            })
            .collect();
        self.bound_requirements(&SwiftType::Conforming, &bound, &projections, place)
    }

    /// What `make` makes, handed the name of the enum's parameter that is the impl's witness,
    /// where the scope is an erased enum's beside the protocol of `trait_item`: generic at that
    /// witness, which proves the trait's own bound and names each of its parameters, and at
    /// `generics`, an associated type's own, whose bounds' witnesses come first.
    fn erased_scoped<Made>(
        &self,
        trait_item: &Trait,
        generics: &Generics,
        place: SpanId,
        make: impl FnOnce(&str) -> Option<Made>,
    ) -> Option<Made> {
        let Some(own) = own_bound(trait_item).and_then(|own| trait_item.generics.bounds.get(own))
        else {
            self.error(place, "rydshift: a trait without its bound of `Self`");
            return None;
        };
        let at = generics.bounds.len();
        let witness = witness_parameter(at);
        // Beside the protocol, each of the trait's type parameters is the witness's associated
        // type, renamed or not.
        let renamed = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .map(|param| {
                let name = self.trait_parameter_name(trait_item, &param.id);
                (param.id.clone(), format!("{witness}.{name}"))
            })
            .collect();
        let mut bounds: Vec<(usize, TraitRef)> =
            generics.bounds.iter().cloned().enumerate().collect();
        bounds.push((at, own.clone()));
        let outer_renamed = self.renamed.replace(renamed);
        let outer_bounds = self.bounds.replace(bounds);
        let outer_own = self.self_bound.replace(None);
        let made = make(&witness);
        self.renamed.replace(outer_renamed);
        self.bounds.replace(outer_bounds);
        self.self_bound.set(outer_own);
        made
    }

    /// The runtime's erased protocol of `witness_protocol`: `Erased<Trait>` of `<Trait>Witness`.
    pub(super) fn erased_protocol(
        &self,
        witness_protocol: &SwiftType,
        place: SpanId,
    ) -> Option<SwiftType> {
        if let SwiftType::Named { path, arguments } = witness_protocol
            && let [module, protocol] = path.as_slice()
            && module == MODULE
            && let Some(name) = protocol.strip_suffix("Witness")
        {
            return Some(SwiftType::Named {
                path: vec![MODULE.to_owned(), format!("Erased{name}")],
                arguments: arguments.clone(),
            });
        }
        self.error(
            place,
            "rydshift: an erased witness of a protocol that is none of the runtime's",
        );
        None
    }

    /// The associated types the erased witness of `bound`, a bound of `declaration`, declares, by
    /// `shape`: each its bound and the projections `declaration` fixes give it, `Any` otherwise,
    /// and the witness of each supertrait the runtime's enum generic at the erased witness and at
    /// what they give that supertrait's.
    fn erased_aliases(
        &self,
        declaration: &AssociatedTypeDeclaration,
        bound: &TraitRef,
        shape: &Erasure,
        iterated: Option<SwiftType>,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let fixed = self.erased_fixed(declaration, bound, place)?;
        let found = |path: &[&str]| {
            let wanted = path.iter().fold(SwiftType::Conforming, |base, name| {
                base.member(name, Vec::new())
            });
            fixed
                .iter()
                .find(|requirement| requirement.left == wanted)
                .map(|requirement: &Requirement| requirement.right.clone())
        };
        if let Some(unmet) = shape.unmet(found) {
            return self.unsupported(
                Some(place),
                &format!(
                    "a bound of an associated type generic over parameters of its own by `{:?}` {unmet}, reached through a type parameter",
                    bound.trait_id
                ),
            );
        }
        let mut aliases = vec![Declaration::TypeAlias {
            name: "Value".to_owned(),
            ty: erased_value(),
        }];
        for name in shape.types {
            aliases.push(Declaration::TypeAlias {
                name: (*name).to_owned(),
                ty: found(&[name]).unwrap_or_else(erased_value),
            });
        }
        for member in shape.members {
            // The impl of `Iterator` an iterator trait's witness names is the one each such bound
            // of the type shares.
            if let (Some(_), Some(iterated)) = (shape.iterated, &iterated) {
                aliases.push(Declaration::TypeAlias {
                    name: member.name.to_owned(),
                    ty: iterated.clone(),
                });
                continue;
            }
            let mut arguments = vec![SwiftType::Conforming];
            arguments.extend(
                member
                    .types
                    .iter()
                    .map(|name| found(&[member.name, name]).unwrap_or_else(erased_value)),
            );
            aliases.push(Declaration::TypeAlias {
                name: member.name.to_owned(),
                ty: SwiftType::Named {
                    path: vec![MODULE.to_owned(), member.runtime.to_owned()],
                    arguments,
                },
            });
        }
        Some(aliases)
    }
}

/// The enum `forwarded` names beside `protocol`, generic at an impl's witness, `witness`, and at
/// what `witnesses` declare, which is the runtime's erased protocol whose `erased` the impl's
/// witness gives by the requirement, and which declares `aliases`.
fn erased_enum(
    protocol: &str,
    witness: &str,
    witnesses: Witnesses,
    forwarded: Forwarded,
    aliases: Vec<Declaration>,
) -> Declaration {
    let mut generics = vec![Generic {
        name: witness.to_owned(),
        conforms: Some(SwiftType::named(protocol, &[])),
    }];
    let handed = witnesses
        .params
        .iter()
        .map(|param| match &param.ty {
            SwiftType::Metatype(ty) => Expression::Metatype((**ty).clone()),
            other => Expression::Metatype(other.clone()),
        })
        .collect();
    generics.extend(witnesses.generics);
    let mut members = aliases;
    let given = Expression::TypeName(SwiftType::named(witness, &[]))
        .member(&forwarded.requirement)
        .call(handed);
    let given = match forwarded.through {
        Some(through) => Expression::TypeName(SwiftType::Named {
            path: vec![MODULE.to_owned(), through.to_owned()],
            arguments: Vec::new(),
        })
        .call(vec![given]),
        None => given,
    };
    members.push(Declaration::StaticComputed {
        name: forwarded.member.to_owned(),
        ty: erased_result(forwarded.witness_protocol),
        get: vec![Statement::Return(Some(given))],
        set: None,
    });
    Declaration::Witness {
        name: forwarded.name,
        generics,
        conforms: vec![forwarded.erased],
        requirements: witnesses.requirements,
        members,
    }
}

/// The enum `name` beside a protocol, at the parameters of an enum of the same scope, generic at
/// `witness` and at what `witnesses` declare.
fn scoped_type(name: &str, witness: &str, witnesses: &Witnesses) -> SwiftType {
    let mut arguments = vec![SwiftType::named(witness, &[])];
    arguments.extend(
        witnesses
            .generics
            .iter()
            .map(|generic| SwiftType::named(&generic.name, &[])),
    );
    SwiftType::Named {
        path: vec![name.to_owned()],
        arguments,
    }
}
