//! The witness of a trait of the crate's for the view of an iterator generic code holds crossed
//! (`generics/handed/iterated.rs`), met by the caller's impl, which the module declares the first
//! time it needs it: generic at the caller's witness, `Impl`, at the caller's iterator and at what
//! each side holds as its items. Each requirement is the impl's, a view it takes handed as what
//! the impl takes of it, a place of one lent as a place of that, written back to the view as the
//! call ends, and what it gives of `Self` viewed as the view it was handed was, or, handed none,
//! as the code that handed the view registered (`iter/CrossedViews.swift`). Each associated type
//! is the impl's, and the witness of a bound on `Self` is the view's.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::IMPL;
use super::members::{impl_member, lent_member, names_value, self_member};
use super::nested::Members;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::handed::iterated::View;
use crate::generics::own_bound;
use crate::paths;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Generic, Literal, Statement,
    Type as SwiftType,
};
use crate::witnesses::associated::bound_member;

/// The generic parameters of a view's forwarder beside the caller's witness: the caller's
/// iterator, what it yields, and what the callee holds as its items.
const SOURCE: &str = "Source";
const SOURCE_ITEM: &str = "SourceItem";
const HELD_ITEM: &str = "HeldItem";

/// The name of the module's forwarder of views it declared `index`th.
fn forwarder_name(index: usize) -> String {
    format!("ViewForwarded{index}")
}

/// The runtime's crossings of views, which the forwarder's requirements reach the impl through.
fn views() -> Expression {
    Expression::TypeName(Runtime::Viewed(Viewed::CrossedViews).ty(Vec::new()))
}

/// The call of the crossing `name` of the runtime's of `value`, a view or a place of one, of the
/// caller's iterator `Source`, toward the impl's `Self`, or from `holder` toward generic code.
fn crossed(name: &str, value: Expression, last: Argument) -> Expression {
    views().member(name).call_with(vec![
        Argument { label: None, value },
        Argument {
            label: None,
            value: Expression::Metatype(SwiftType::named(SOURCE, &[])),
        },
        last,
    ])
}

/// What the impl takes of `value`, a view.
fn taken(value: Expression) -> Expression {
    crossed(
        "taken",
        value,
        Argument {
            label: Some("as".to_owned()),
            value: Expression::Metatype(impl_member(VALUE)),
        },
    )
}

/// What generic code holds of `value`, a `Self` the impl gives, viewed as `holder` is.
fn given(value: Expression, holder: Option<&Expression>) -> Expression {
    crossed(
        "given",
        value,
        Argument {
            label: Some("from".to_owned()),
            value: holder.cloned().unwrap_or(Expression::Literal(Literal::Nil)),
        },
    )
}

/// The member of the forwarder that meets `requirement` by the impl's, or why it cannot: a
/// requirement that takes or gives the view inside another type.
fn viewed_member(requirement: &SwiftFunction) -> Result<SwiftFunction, &'static str> {
    let members: Members = Vec::new();
    let mut statements = Vec::new();
    let mut deferred = Vec::new();
    let mut arguments = Vec::new();
    // The view a `Self` given back is viewed as: the first the requirement takes or is lent.
    let holder: Option<Expression> = requirement.params.iter().find_map(|param| {
        let name = Expression::name(&param.name);
        if self_member(&param.ty, &members).is_some() {
            Some(name)
        } else if lent_member(&param.ty, &members).is_some() {
            Some(name.member("value"))
        } else {
            None
        }
    });
    for param in &requirement.params {
        let name = Expression::name(&param.name);
        let argument = if self_member(&param.ty, &members).is_some() && param.inout {
            let held = format!("{}_held", param.name);
            statements.push(Statement::Var {
                name: held.clone(),
                ty: None,
                value: Some(taken(name.clone())),
            });
            deferred.push(Statement::Assign {
                target: name.clone(),
                value: given(Expression::name(&held), Some(&name)),
            });
            Expression::InOut(Box::new(Expression::name(&held)))
        } else if self_member(&param.ty, &members).is_some() {
            taken(name)
        } else if lent_member(&param.ty, &members).is_some() {
            let lent = format!("{}_lent", param.name);
            statements.push(Statement::Let {
                name: lent.clone(),
                ty: None,
                value: Some(crossed(
                    "lent",
                    name,
                    Argument {
                        label: Some("as".to_owned()),
                        value: Expression::Metatype(impl_member(VALUE)),
                    },
                )),
            });
            deferred.push(Statement::Expression(
                Expression::name(&lent).member("1").call(Vec::new()),
            ));
            Expression::name(&lent).member("0")
        } else if names_value(&param.ty, &members) {
            return Err("a requirement that takes the view of an iterator inside another type");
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
    let given_back = if self_member(&requirement.output, &members).is_some() {
        given(called, holder.as_ref())
    } else if names_value(&requirement.output, &members) {
        return Err("a requirement that gives the view of an iterator inside another type");
    } else {
        called
    };
    if !deferred.is_empty() {
        statements.push(Statement::Defer(deferred));
    }
    statements.push(Statement::Return(Some(given_back)));
    Ok(SwiftFunction {
        body: Some(statements),
        ..requirement.clone()
    })
}

impl<'ir> SwiftCodegen<'ir> {
    /// The witness at `view` of the trait of the crate's `symbol`, met by `caller`, the caller's
    /// impl: the module's forwarder of its views.
    pub(crate) fn view_forwarder(
        &self,
        symbol: SymbolId,
        caller: SwiftType,
        view: &View,
        place: SpanId,
    ) -> Option<SwiftType> {
        let index = self.view_forwarder_index(symbol, place)?;
        let mut path = paths::namespace(self.module);
        path.push(forwarder_name(index));
        Some(SwiftType::Named {
            path,
            arguments: vec![
                caller,
                view.source.clone(),
                view.source_item.clone(),
                view.item.clone(),
            ],
        })
    }

    /// The index of the module's forwarder of views of the trait `symbol`, declared the first time
    /// it is asked for.
    fn view_forwarder_index(&self, symbol: SymbolId, place: SpanId) -> Option<usize> {
        if let Some(known) = self
            .view_forwarders
            .borrow()
            .iter()
            .position(|(forwarded, _)| *forwarded == symbol)
        {
            return Some(known);
        }
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(place, "rydshift: a trait the crate does not have");
            return None;
        };
        let Some(own) = own_bound(trait_item) else {
            self.error(place, "rydshift: a trait without its bound of `Self`");
            return None;
        };
        let protocol = self.witness_protocol(TraitId::User(symbol), place)?;
        // Numbered by its entry, so a forwarder of a supertrait made while it is made takes
        // another number, and one of the trait itself names it.
        let index = {
            let mut forwarders = self.view_forwarders.borrow_mut();
            forwarders.push((symbol, None));
            forwarders.len().saturating_sub(1)
        };
        let made = self.trait_scoped(trait_item, own, || {
            self.view_forwarder_declaration(trait_item, protocol, forwarder_name(index), own, place)
        })?;
        let mut forwarders = self.view_forwarders.borrow_mut();
        let Some(entry) = forwarders.get_mut(index) else {
            self.error(
                place,
                "rydshift: a forwarder of views the module did not number",
            );
            return None;
        };
        entry.1 = Some(made);
        Some(index)
    }

    /// The forwarder of views of `trait_item`, whose protocol is `protocol` and whose own bound
    /// is at `own`, named `name`.
    fn view_forwarder_declaration(
        &self,
        trait_item: &'ir Trait,
        protocol: SwiftType,
        name: String,
        own: usize,
        place: SpanId,
    ) -> Option<Declaration> {
        let members = self.protocol_requirements(trait_item, own, place)?;
        let view = View::of(
            SwiftType::named(SOURCE, &[]),
            SwiftType::named(SOURCE_ITEM, &[]),
            SwiftType::named(HELD_ITEM, &[]),
        );
        let is_self = |ty: &Type| matches!(ty, Type::Parameter(param) if param.is_self);
        let mut forwarded = Vec::new();
        for member in &members {
            match member {
                Declaration::AssociatedType {
                    name, requirements, ..
                } if name == VALUE => {
                    if !requirements.is_empty() {
                        return self.unsupported(
                            Some(place),
                            "a trait of the crate's whose protocol bounds its `Value`, as the bound of a type parameter generic code takes an iterator of a closure for",
                        );
                    }
                    forwarded.push(Declaration::TypeAlias {
                        name: VALUE.to_owned(),
                        ty: view.held.clone(),
                    });
                }
                Declaration::AssociatedType { name, .. } => {
                    // The witness of a bound of the trait on `Self` is the view's; any other
                    // member is the impl's.
                    let on_self = trait_item
                        .generics
                        .bounds
                        .iter()
                        .enumerate()
                        .find(|(position, bound)| {
                            *position != own
                                && bound_member(*position) == *name
                                && is_self(&bound.self_ty)
                        })
                        .map(|(_, bound)| bound);
                    let ty = match on_self {
                        Some(bound) => self.crossed_view_witness(
                            &view,
                            bound.trait_id,
                            &impl_member(name),
                            place,
                        )?,
                        None => impl_member(name),
                    };
                    forwarded.push(Declaration::TypeAlias {
                        name: name.clone(),
                        ty,
                    });
                }
                Declaration::Function(requirement) => match viewed_member(requirement) {
                    Ok(function) => forwarded.push(Declaration::Function(function)),
                    Err(what) => return self.unsupported(Some(place), what),
                },
                Declaration::MainActor(_)
                | Declaration::Entry(_)
                | Declaration::Namespace { .. }
                | Declaration::Extension { .. }
                | Declaration::Conformance { .. }
                | Declaration::Struct { .. }
                | Declaration::GenericStruct { .. }
                | Declaration::Enum { .. }
                | Declaration::Stored { .. }
                | Declaration::Computed { .. }
                | Declaration::StaticComputed { .. }
                | Declaration::Initializer { .. }
                | Declaration::OverridingInitializer { .. }
                | Declaration::Override(_)
                | Declaration::Private(_)
                | Declaration::Static { .. }
                | Declaration::Protocol { .. }
                | Declaration::TypeAlias { .. }
                | Declaration::Class { .. }
                | Declaration::FinalClass { .. }
                | Declaration::Deinit(_)
                | Declaration::Witness { .. } => {
                    return self.unsupported(
                        Some(place),
                        "a trait of the crate's whose protocol requires other than types and functions, as the bound of a type parameter generic code takes an iterator of a closure for",
                    );
                }
            }
        }
        let generics = vec![
            Generic {
                name: IMPL.to_owned(),
                conforms: Some(protocol.clone()),
            },
            Generic {
                name: SOURCE.to_owned(),
                conforms: None,
            },
            Generic {
                name: SOURCE_ITEM.to_owned(),
                conforms: None,
            },
            Generic {
                name: HELD_ITEM.to_owned(),
                conforms: None,
            },
        ];
        Some(Declaration::Witness {
            name,
            generics,
            conforms: vec![protocol],
            requirements: Vec::new(),
            members: forwarded,
        })
    }

    /// The forwarders of views the module declares.
    pub(crate) fn view_forwarder_declarations(&self) -> Vec<Declaration> {
        self.view_forwarders
            .take()
            .into_iter()
            .filter_map(|(_, made)| made)
            .collect()
    }
}
