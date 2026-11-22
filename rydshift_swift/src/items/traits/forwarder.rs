//! The witness of a trait of the crate's for a value of the program's that generic code holds as
//! a function, which the module that needs it declares the first time it does: generic at the
//! witness of the value's own impl and at the holder, the runtime's `Owning` made of the value
//! (`ProgramHolder`), so it names nothing of the code that hands it. Each requirement is the
//! impl's, the value read through the holder, its place written through it, and a value of
//! `Self` given back made a function as the holder was. Each associated type is the impl's, and
//! the witness of a bound on `Self` reads the value's own impl through the holder in turn.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, Type};

use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::own_bound;
use crate::generics::program_witnesses::sides::{Side, side_type};
use crate::generics::program_witnesses::standard::{self_argument_variant, std_program_witness};
use crate::paths;
use crate::runtime::{Form, ProgramName, Runtime, SideHolder, SideOf};
use crate::swift::{Declaration, Generic, Relation, Requirement, Type as SwiftType};
use crate::witnesses::associated::{associated_bound_member, bound_member};

pub(crate) mod converted;
mod members;
pub(crate) mod nested;
pub(crate) mod viewed;

use members::{forwarded_member, impl_member, makes_value};
use nested::{Members, ProgramLeaves, impl_type, is_member, member_type};

/// The generic parameter that is the witness of the value's own impl.
pub(crate) const IMPL: &str = "Impl";
/// The generic parameter that is what holds the value as a function.
const HELD: &str = "Held";
/// The generic parameter that makes the function of a new value of the type.
const MAKING: &str = "Making";

/// How a witness of a trait of a value held as a function takes what the trait names beside the
/// value: whether the trait's argument is the value's own type, which picks the runtime's witness
/// that takes it, the side of each type the runtime's witness takes one for (`Form::sides`), and
/// the members of a trait of the crate's that hold the value's type, by their names in its
/// protocol.
#[derive(Clone)]
pub(crate) struct Sides {
    pub(crate) argument_is_program: bool,
    pub(crate) sides: Vec<Side>,
    pub(crate) members: Members,
}

/// What the module's forwarder of a trait of the crate's is keyed by: the trait, and the members
/// of its protocol that are the value's type.
pub(crate) type ForwarderKey = (SymbolId, Members);

/// How the bound `bound`, a bound of `trait_item` on `Self`, takes what its trait names: `Self`
/// itself where its argument is `Self` or the trait fixes its associated type at `Self`, as it is
/// where neither names `Self`. None where one holds `Self` inside another type, which a forwarder
/// generic at the value's impl has no type of.
fn bound_sides(trait_item: &Trait, bound: &TraitRef, members: Members) -> Option<Sides> {
    let is_self = |ty: &Type| matches!(ty, Type::Parameter(param) if param.is_self);
    let names_self = |ty: &Type| {
        let found = std::cell::Cell::new(false);
        ty.replaced(&|part| {
            if is_self(part) {
                found.set(true);
            }
            None
        });
        found.get()
    };
    let argument_is_program = bound.arguments.first().is_some_and(is_self);
    let side_members = match bound.trait_id {
        TraitId::Std(standard) => std_variant(standard, argument_is_program)
            .and_then(ProgramName::form)
            .map_or(&[][..], Form::sides),
        TraitId::User(_) => &[],
    };
    let sides = side_members
        .iter()
        .map(|member| {
            let given = match member.of {
                SideOf::Argument => bound.arguments.first(),
                SideOf::Associated(associated) => {
                    trait_item.generics.projections.iter().find_map(|equality| {
                        matches!(
                            &equality.projection,
                            Type::Projection { trait_ref, associated: AssociatedTypeId::Std(fixed) }
                                if *fixed == associated
                                    && trait_ref.trait_id == bound.trait_id
                                    && is_self(&trait_ref.self_ty)
                        )
                        .then_some(&equality.value)
                    })
                }
            };
            match given {
                Some(ty) if is_self(ty) => Some(Side::Held),
                Some(ty) if names_self(ty) => None,
                Some(_) | None => Some(Side::AsIs),
            }
        })
        .collect::<Option<Vec<Side>>>()?;
    Some(Sides {
        argument_is_program,
        sides,
        members,
    })
}

/// A forwarder the module declares: its index, its declaration, and whether it makes new values.
pub(crate) struct Forwarder {
    index: usize,
    declaration: Declaration,
    makes: bool,
}

/// The runtime's witness of `standard` of a value held as a function, the variant that takes the
/// value's own type where the trait's argument is it.
pub(crate) fn std_variant(standard: StdTrait, argument_is_program: bool) -> Option<ProgramName> {
    let name = std_program_witness(standard)?;
    Some(if argument_is_program {
        self_argument_variant(name).unwrap_or(name)
    } else {
        name
    })
}

/// The name of the module's forwarder it declared `index`th.
fn forwarder_name(index: usize) -> String {
    format!("ProgramForwarded{index}")
}

impl<'ir> SwiftCodegen<'ir> {
    /// The forwarder of `trait_item`'s protocol, `protocol`, named `name`: its members those of
    /// the protocol, whose own bound is at `own`. None where the protocol constrains `Value`,
    /// where a requirement takes or gives it other than `forwarded_member` forwards, or where a
    /// bound on `Self` is by a trait whose value's own impl nothing reads through a holder.
    fn program_forwarder(
        &self,
        trait_item: &'ir Trait,
        protocol: SwiftType,
        name: String,
        own: usize,
        selves: &Members,
        place: SpanId,
    ) -> Option<(Declaration, bool)> {
        let members = self.protocol_requirements(trait_item, own, place)?;
        let held = SwiftType::named(HELD, &[]);
        // Whether `ty` is `Self`, or a parameter of the trait that is the value's type.
        let is_value = |ty: &Type| match ty {
            Type::Parameter(param) => {
                param.is_self
                    || member_type(selves, &self.trait_parameter_name(trait_item, param))
                        == Some(&SwiftType::named(VALUE, &[]))
            }
            _ => false,
        };
        // The bound whose witness the protocol's member `name` is, where the value is what it
        // bounds: a bound of the trait on `Self` or on one of its parameters that is the value's
        // type, or one of an associated type that is.
        let on_self = |name: &str| -> Option<&TraitRef> {
            let of_trait = trait_item
                .generics
                .bounds
                .iter()
                .enumerate()
                .find(|(position, bound)| {
                    *position != own && bound_member(*position) == name && is_value(&bound.self_ty)
                })
                .map(|(_, bound)| bound);
            of_trait.or_else(|| {
                trait_item.associated_types.iter().find_map(|declaration| {
                    let associated = self.associated_name(&declaration.id)?;
                    if member_type(selves, &associated) != Some(&SwiftType::named(VALUE, &[])) {
                        return None;
                    }
                    declaration
                        .bounds
                        .iter()
                        .enumerate()
                        .find(|(position, _)| {
                            associated_bound_member(&associated, *position) == name
                        })
                        .map(|(_, bound)| bound)
                })
            })
        };
        // It makes values where a requirement does, or the witness of a bound on `Self` does.
        let mut makes = false;
        for member in &members {
            match member {
                Declaration::Function(requirement) => makes |= makes_value(requirement, selves),
                Declaration::AssociatedType { name, .. } => {
                    if let Some(bound) = on_self(name) {
                        let sides =
                            bound_sides(trait_item, bound, self.bound_selves(bound, &is_value))?;
                        makes |= self.bound_makes(bound.trait_id, &sides, place)?;
                    }
                }
                _ => return None,
            }
        }
        let maker = || makes.then(|| SwiftType::named(MAKING, &[]));
        let mut forwarded = Vec::new();
        for member in &members {
            match member {
                Declaration::AssociatedType {
                    name, requirements, ..
                } if name == VALUE => {
                    if !requirements.is_empty() {
                        return None;
                    }
                    forwarded.push(Declaration::TypeAlias {
                        name: VALUE.to_owned(),
                        ty: held.clone(),
                    });
                }
                // A member that holds the value's type is that type as generic code holds it.
                Declaration::AssociatedType { name, .. } if is_member(selves, name) => {
                    forwarded.push(Declaration::TypeAlias {
                        name: name.clone(),
                        ty: member_type(selves, name)?.clone(),
                    });
                }
                Declaration::AssociatedType { name, .. } => {
                    let ty = match on_self(name) {
                        Some(bound) => self.held_bound(
                            bound.trait_id,
                            impl_member(name),
                            held.clone(),
                            &maker,
                            bound_sides(trait_item, bound, self.bound_selves(bound, &is_value))?,
                            place,
                        )?,
                        None => impl_member(name),
                    };
                    forwarded.push(Declaration::TypeAlias {
                        name: name.clone(),
                        ty,
                    });
                }
                Declaration::Function(requirement) => {
                    forwarded.push(forwarded_member(requirement, selves)?);
                }
                _ => return None,
            }
        }
        let mut generics = vec![
            Generic {
                name: IMPL.to_owned(),
                conforms: Some(protocol.clone()),
            },
            Generic {
                name: HELD.to_owned(),
                conforms: Some(Runtime::Program(ProgramName::Holder).ty(Vec::new())),
            },
        ];
        // The impl's member of each that holds the value's type is that type as the impl holds it.
        let mut requirements: Vec<Requirement> = selves
            .iter()
            .map(|(member, expanded)| Requirement {
                left: impl_member(member),
                relation: Relation::Same,
                right: impl_type(
                    expanded,
                    &ProgramLeaves {
                        members: selves,
                        holder: None,
                    },
                ),
            })
            .collect();
        if makes {
            generics.push(Generic {
                name: MAKING.to_owned(),
                conforms: Some(Runtime::Program(ProgramName::Making).ty(Vec::new())),
            });
            requirements.push(Requirement {
                left: SwiftType::named(MAKING, &["Held"]),
                relation: Relation::Same,
                right: held,
            });
            requirements.push(Requirement {
                left: SwiftType::named(MAKING, &["Program"]),
                relation: Relation::Same,
                right: impl_member(VALUE),
            });
        }
        Some((
            Declaration::Witness {
                name,
                generics,
                conforms: vec![protocol],
                requirements,
                members: forwarded,
            },
            makes,
        ))
    }

    /// The members of the protocol of `bound`'s trait that are the value's type: each parameter
    /// the bound hands what `is_value` says is it.
    fn bound_selves(&self, bound: &TraitRef, is_value: &dyn Fn(&Type) -> bool) -> Members {
        let TraitId::User(symbol) = bound.trait_id else {
            return Vec::new();
        };
        let Some(bound_trait) = self.context.index.trait_item(symbol) else {
            return Vec::new();
        };
        bound_trait
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .zip(&bound.arguments)
            .filter(|(_, argument)| is_value(argument))
            .map(|(param, _)| {
                (
                    self.trait_parameter_name(bound_trait, &param.id),
                    SwiftType::named(VALUE, &[]),
                )
            })
            .collect()
    }

    /// Whether the witness of `trait_id` of a value held as a function, taking what `sides` says
    /// is the value's type, makes new values of it, or drops values of its type by what makes
    /// them.
    fn bound_makes(&self, trait_id: TraitId, sides: &Sides, place: SpanId) -> Option<bool> {
        match trait_id {
            TraitId::User(symbol) => Some(
                self.program_forwarder_index((symbol, sides.members.clone()), place)?
                    .1,
            ),
            TraitId::Std(standard) => {
                let form = std_variant(standard, sides.argument_is_program)?.form()?;
                let crosses =
                    sides
                        .sides
                        .iter()
                        .zip(form.sides())
                        .any(|(side, member)| match side {
                            Side::AsIs => false,
                            Side::Held => member.holder != SideHolder::Held,
                            Side::Crossed { .. } => true,
                        });
                Some(
                    crosses
                        || matches!(
                            form,
                            Form::Made
                                | Form::MadeSided(_)
                                | Form::MadeOfValues
                                | Form::HeldOfValues
                        ),
                )
            }
        }
    }

    /// The witness of `trait_id` of a value held by `held` whose own impl's witness is `own`:
    /// the module's forwarder of a trait of the crate's that has one, and the runtime's of a
    /// trait of the standard library's it reads through the holder.
    pub(crate) fn held_bound(
        &self,
        trait_id: TraitId,
        own: SwiftType,
        held: SwiftType,
        maker: &dyn Fn() -> Option<SwiftType>,
        sides: Sides,
        place: SpanId,
    ) -> Option<SwiftType> {
        match trait_id {
            TraitId::User(symbol) => {
                let (index, makes) =
                    self.program_forwarder_index((symbol, sides.members), place)?;
                let mut path = paths::namespace(self.module);
                path.push(forwarder_name(index));
                let mut arguments = vec![own, held];
                if makes {
                    arguments.push(maker()?);
                }
                Some(SwiftType::Named { path, arguments })
            }
            TraitId::Std(standard) => {
                let name = std_variant(standard, sides.argument_is_program)?;
                let form = name.form()?;
                let mut sided = Vec::new();
                for (position, member) in form.sides().iter().enumerate() {
                    let side = sides.sides.get(position).unwrap_or(&Side::AsIs);
                    sided.push(side_type(side, member, &own, &held, maker)?);
                }
                let mut arguments = match form {
                    Form::Held => vec![own, held],
                    Form::Made => vec![own, maker()?],
                    Form::HeldSided(_) => vec![own, held],
                    Form::MadeSided(_) => vec![own, maker()?],
                    Form::Through(_) => {
                        let reached = Runtime::Program(ProgramName::Through)
                            .ty(vec![held, own.clone().member(VALUE, Vec::new())]);
                        vec![own, reached]
                    }
                    Form::Itself => vec![held],
                    // A forwarder generic at the value's impl drops values of its type by what its
                    // maker makes of them.
                    Form::MadeOfValues => {
                        let maker = maker()?;
                        let glue = Runtime::Program(ProgramName::MadeGlue).ty(vec![maker.clone()]);
                        vec![own, maker, glue]
                    }
                    Form::HeldOfValues => {
                        let glue = Runtime::Program(ProgramName::MadeGlue).ty(vec![maker()?]);
                        vec![own, held, glue]
                    }
                };
                arguments.extend(sided);
                Some(Runtime::Program(name).ty(arguments))
            }
        }
    }

    /// The index of the module's forwarder of the trait and the members `key` names, declared the
    /// first time it is asked for, and whether it makes new values; None where its protocol has
    /// none.
    fn program_forwarder_index(&self, key: ForwarderKey, place: SpanId) -> Option<(usize, bool)> {
        if let Some((_, known)) = self
            .program_forwarders
            .borrow()
            .iter()
            .find(|(forwarded, _)| *forwarded == key)
        {
            return known
                .as_ref()
                .map(|forwarder| (forwarder.index, forwarder.makes));
        }
        let (symbol, selves) = key.clone();
        let trait_item = self.context.index.trait_item(symbol)?;
        let own = own_bound(trait_item)?;
        let protocol = self.witness_protocol(TraitId::User(symbol), place)?;
        // Numbered by its entry, so one made while it is made takes another number, and held as
        // unknown meanwhile.
        let index = {
            let mut forwarders = self.program_forwarders.borrow_mut();
            forwarders.push((key.clone(), None));
            forwarders.len().saturating_sub(1)
        };
        let made = self.trait_scoped(trait_item, own, || {
            self.program_forwarder(
                trait_item,
                protocol,
                forwarder_name(index),
                own,
                &selves,
                place,
            )
        });
        let mut forwarders = self.program_forwarders.borrow_mut();
        let entry = forwarders
            .iter_mut()
            .find(|(forwarded, _)| *forwarded == key)?;
        entry.1 = made.map(|(declaration, makes)| Forwarder {
            index,
            declaration,
            makes,
        });
        entry
            .1
            .as_ref()
            .map(|forwarder| (forwarder.index, forwarder.makes))
    }

    /// The forwarders the module declares.
    pub(crate) fn program_forwarder_declarations(&self) -> Vec<Declaration> {
        self.program_forwarders
            .take()
            .into_iter()
            .filter_map(|(_, made)| made.map(|forwarder| forwarder.declaration))
            .collect()
    }
}
