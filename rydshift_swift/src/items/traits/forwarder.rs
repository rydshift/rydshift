//! The witness of a trait of the crate's for a value of the program's that generic code holds as
//! a function, which the module that needs it declares the first time it does: generic at the
//! witness of the value's own impl and at the holder, the runtime's `Owning` made of the value
//! (`ProgramHolder`), so it names nothing of the code that hands it. Each requirement is the
//! impl's, the value read through the holder, its place written through it, and a value of
//! `Self` given back made a function as the holder was. Each associated type is the impl's, and
//! the witness of a bound on `Self` reads the value's own impl through the holder in turn.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::own_bound;
use crate::generics::program_witnesses::std_program_witness;
use crate::paths;
use crate::runtime::{Form, ProgramName, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Generic, Relation, Requirement,
    Statement, Type as SwiftType,
};
use crate::witnesses::associated::bound_member;

/// The generic parameter that is the witness of the value's own impl.
const IMPL: &str = "Impl";
/// The generic parameter that is what holds the value as a function.
const HELD: &str = "Held";
/// The generic parameter that makes the function of a new value of the type.
const MAKING: &str = "Making";

/// Which of what an operator's trait takes beside the value and what it gives is the program's
/// type itself, which generic code holds as the function.
#[derive(Clone, Copy)]
pub(crate) struct Sides {
    pub(crate) rhs: bool,
    pub(crate) output: bool,
}

/// The side the witness of an operator of the value `own` witnesses takes or gives its
/// associated type `member` by, as `held` holds the value: through it where `is_program`.
fn side(own: &SwiftType, member: &str, held: &SwiftType, is_program: bool) -> SwiftType {
    let name = if is_program {
        ProgramName::HeldSide
    } else {
        ProgramName::AsIs
    };
    Runtime::Program(name).ty(vec![held.clone(), own.clone().member(member, Vec::new())])
}

/// Which of what the operator `bound`, a bound of `trait_item` on `Self`, takes beside the value
/// and gives is `Self`: its right-hand side as an argument of the bound, its output as the trait
/// fixes it.
fn bound_sides(trait_item: &Trait, bound: &TraitRef) -> Sides {
    let is_self = |ty: &Type| matches!(ty, Type::Parameter(param) if param.is_self);
    Sides {
        rhs: bound.arguments.first().is_some_and(is_self),
        output: trait_item.generics.projections.iter().any(|equality| {
            matches!(
                &equality.projection,
                Type::Projection { trait_ref, associated: AssociatedTypeId::Std(StdAssociatedType::Output) }
                    if trait_ref.trait_id == bound.trait_id && is_self(&trait_ref.self_ty)
            ) && is_self(&equality.value)
        }),
    }
}

/// A forwarder the module declares: its index, its declaration, and whether it makes new values.
pub(crate) struct Forwarder {
    index: usize,
    declaration: Declaration,
    makes: bool,
}

/// The name of the module's forwarder it declared `index`th.
fn forwarder_name(index: usize) -> String {
    format!("ProgramForwarded{index}")
}

/// Whether `ty` names the protocol's `Value` anywhere in it.
fn names_value(ty: &SwiftType) -> bool {
    match ty {
        SwiftType::Named { path, arguments } => {
            matches!(path.as_slice(), [only] if only == VALUE) || arguments.iter().any(names_value)
        }
        SwiftType::Tuple(parts) | SwiftType::Opaque(parts) => parts.iter().any(names_value),
        SwiftType::Metatype(inner) | SwiftType::Existential(inner) => names_value(inner),
        SwiftType::Function {
            params,
            throws,
            output,
        } => {
            params.iter().any(names_value)
                || throws.as_deref().is_some_and(names_value)
                || names_value(output)
        }
        SwiftType::Member {
            base, arguments, ..
        } => names_value(base) || arguments.iter().any(names_value),
        SwiftType::Conforming => false,
    }
}

/// The impl's member `name`, `Impl.name`.
fn impl_member(name: &str) -> SwiftType {
    SwiftType::named(IMPL, &[name])
}

/// Whether `requirement` makes a new value of `Value` without being handed one, which the
/// forwarder makes the function of by its maker.
fn makes_value(requirement: &SwiftFunction) -> bool {
    let value = SwiftType::named(VALUE, &[]);
    let lent = Runtime::MutRef.ty(vec![value.clone()]);
    requirement.output == value
        && !requirement
            .params
            .iter()
            .any(|param| param.ty == value || param.ty == lent)
}

/// The member of the forwarder that meets `requirement` by the impl's: a value of `Value` read
/// through its holder, a `MutRef` of one the place the holder holds, one taken `inout` written
/// back to that place however the call ends, and a value of `Self` given back made a function as
/// the holder it was handed was, or by the maker where it was handed none. None where it takes or
/// gives `Value` any other way.
fn forwarded_member(requirement: &SwiftFunction) -> Option<Declaration> {
    let value = SwiftType::named(VALUE, &[]);
    let lent = Runtime::MutRef.ty(vec![value.clone()]);
    let read_as = || vec![Expression::Metatype(impl_member(VALUE))];
    let mut statements = Vec::new();
    let mut arguments = Vec::new();
    let mut holder: Option<Expression> = None;
    for param in &requirement.params {
        let name = Expression::name(&param.name);
        let argument = if param.ty == value && param.inout {
            let place = format!("{}_place", param.name);
            let held = format!("{}_held", param.name);
            statements.push(Statement::Let {
                name: place.clone(),
                ty: None,
                value: Some(name.clone().member("programPlace").call(read_as())),
            });
            statements.push(Statement::Var {
                name: held.clone(),
                ty: None,
                value: Some(Expression::name(&place).member("value")),
            });
            statements.push(Statement::Defer(vec![Statement::Assign {
                target: Expression::name(&place).member("value"),
                value: Expression::name(&held),
            }]));
            holder.get_or_insert(name);
            Expression::InOut(Box::new(Expression::name(&held)))
        } else if param.ty == value {
            holder.get_or_insert(name.clone());
            name.member("programValue").call(read_as())
        } else if param.ty == lent {
            holder.get_or_insert(name.clone().member("value"));
            name.member("value").member("programPlace").call(read_as())
        } else if names_value(&param.ty) {
            return None;
        } else if param.inout {
            Expression::InOut(Box::new(name))
        } else {
            name
        };
        arguments.push(Argument {
            label: param.label.clone(),
            value: argument,
        });
    }
    let called = Expression::TypeName(SwiftType::named(IMPL, &[]))
        .member(&requirement.name)
        .call_with(arguments);
    let called = if requirement.throws.is_some() {
        called.tried()
    } else {
        called
    };
    let given = if requirement.output == value {
        match holder {
            Some(holder) => holder.member("remade").call(vec![called]),
            None => Expression::TypeName(SwiftType::named(MAKING, &[]))
                .member("made")
                .call(vec![called]),
        }
    } else if names_value(&requirement.output) {
        return None;
    } else {
        called
    };
    statements.push(Statement::Return(Some(given)));
    Some(Declaration::Function(SwiftFunction {
        body: Some(statements),
        ..requirement.clone()
    }))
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
        place: SpanId,
    ) -> Option<(Declaration, bool)> {
        let members = self.protocol_requirements(trait_item, own, place)?;
        let held = SwiftType::named(HELD, &[]);
        let on_self = |name: &str| {
            trait_item
                .generics
                .bounds
                .iter()
                .enumerate()
                .find(|(position, bound)| {
                    *position != own
                        && bound_member(*position) == name
                        && matches!(&bound.self_ty, Type::Parameter(param) if param.is_self)
                })
                .map(|(_, bound)| bound)
        };
        // It makes values where a requirement does, or the witness of a bound on `Self` does.
        let mut makes = false;
        for member in &members {
            match member {
                Declaration::Function(requirement) => makes |= makes_value(requirement),
                Declaration::AssociatedType { name, .. } => {
                    if let Some(bound) = on_self(name) {
                        makes |= self.bound_makes(bound.trait_id, place)?;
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
                Declaration::AssociatedType { name, .. } => {
                    let ty = match on_self(name) {
                        Some(bound) => self.held_bound(
                            bound.trait_id,
                            impl_member(name),
                            held.clone(),
                            &maker,
                            bound_sides(trait_item, bound),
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
                    forwarded.push(forwarded_member(requirement)?);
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
        let mut requirements = Vec::new();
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

    /// Whether the witness of `trait_id` of a value held as a function makes new values of it.
    fn bound_makes(&self, trait_id: TraitId, place: SpanId) -> Option<bool> {
        match trait_id {
            TraitId::User(symbol) => Some(self.program_forwarder_index(symbol, place)?.1),
            TraitId::Std(standard) => Some(std_program_witness(standard)?.form()? == Form::Made),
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
                let (index, makes) = self.program_forwarder_index(symbol, place)?;
                let mut path = paths::namespace(self.module);
                path.push(forwarder_name(index));
                let mut arguments = vec![own, held];
                if makes {
                    arguments.push(maker()?);
                }
                Some(SwiftType::Named { path, arguments })
            }
            TraitId::Std(standard) => {
                let name = std_program_witness(standard)?;
                let rhs = side(&own, "Rhs", &held, sides.rhs);
                let output = side(&own, "Output", &held, sides.output);
                let arguments = match name.form()? {
                    Form::Held => vec![own, held],
                    Form::Made => vec![own, maker()?],
                    Form::Operator => vec![own, held, rhs, output],
                    Form::Assign => vec![own, held, rhs],
                    Form::Unary => vec![own, held, output],
                };
                Some(Runtime::Program(name).ty(arguments))
            }
        }
    }

    /// The index of the module's forwarder of the trait `symbol`, declared the first time it is
    /// asked for, and whether it makes new values; None where its protocol has none.
    fn program_forwarder_index(&self, symbol: SymbolId, place: SpanId) -> Option<(usize, bool)> {
        if let Some((_, known)) = self
            .program_forwarders
            .borrow()
            .iter()
            .find(|(forwarded, _)| *forwarded == symbol)
        {
            return known
                .as_ref()
                .map(|forwarder| (forwarder.index, forwarder.makes));
        }
        let trait_item = self.context.index.trait_item(symbol)?;
        let own = own_bound(trait_item)?;
        let protocol = self.witness_protocol(TraitId::User(symbol), place)?;
        // Numbered by its entry, so one made while it is made takes another number, and held as
        // unknown meanwhile.
        let index = {
            let mut forwarders = self.program_forwarders.borrow_mut();
            forwarders.push((symbol, None));
            forwarders.len().saturating_sub(1)
        };
        let made = self.trait_scoped(trait_item, own, || {
            self.program_forwarder(trait_item, protocol, forwarder_name(index), own, place)
        });
        let mut forwarders = self.program_forwarders.borrow_mut();
        let entry = forwarders
            .iter_mut()
            .find(|(forwarded, _)| *forwarded == symbol)?;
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
