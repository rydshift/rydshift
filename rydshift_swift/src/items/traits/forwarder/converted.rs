//! The witness of a trait of the crate's for a form of a type the caller holds otherwise, met by
//! the caller's impl, which the module declares the first time it needs it: generic at the
//! caller's witness, `Impl`, and at the form, `Form`. Each requirement is the impl's, a value of
//! the form it takes crossed to the caller's form and one it gives crossed back, each as the code
//! that handed a view registered of the two (`iter/CrossedViews.swift`), inside the types
//! `nested.rs` crosses; each associated type is the impl's, and the witness of a bound on `Self`
//! the one at the form as a bound on the impl's own iterator is (`handed/iterated/converted.rs`),
//! of the form and what it yields, `FormItem`.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::IMPL;
use super::members::{impl_member, member_name};
use super::nested::{Leaves, Toward, crossed, impl_type};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::handed::iterated::converted::ImplForm;
use crate::generics::own_bound;
use crate::paths;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Generic, Statement,
    Type as SwiftType,
};
use crate::witnesses::associated::bound_member;

/// The generic parameters of a converted forwarder that are the form it meets the trait at, an
/// iterator, and what that form yields.
const FORM: &str = "Form";
const FORM_ITEM: &str = "FormItem";

/// What a converted forwarder meets where what a requirement takes or gives holds the form in a
/// type nothing crosses.
const NESTED: &str = "a requirement that takes or gives a form of a type the caller holds otherwise inside a type nothing crosses, as the bound of a trait object's method";

/// The runtime's witness of `trait_id` at a form of a type the caller holds otherwise, by the
/// caller's impl through the crossing of the two forms, where it has one.
pub(crate) fn converted_runtime(trait_id: TraitId) -> Option<Viewed> {
    if trait_id == TraitId::Std(StdTrait::Clone) {
        Some(Viewed::ConvertedClone)
    } else if trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) {
        Some(Viewed::ConvertedDebug)
    } else if trait_id == TraitId::Std(StdTrait::Default) {
        Some(Viewed::ConvertedDefault)
    } else {
        None
    }
}

/// The name of the module's converted forwarder it declared `index`th.
fn forwarder_name(index: usize) -> String {
    format!("ConvertedForwarded{index}")
}

/// `value` as `other`, by what the code that handed a view registered of the two.
fn converted(value: Expression, other: SwiftType) -> Expression {
    Expression::TypeName(Runtime::Viewed(Viewed::CrossedViews).ty(Vec::new()))
        .member("converted")
        .call_with(vec![
            Argument { label: None, value },
            Argument {
                label: Some("as".to_owned()),
                value: Expression::Metatype(other),
            },
        ])
}

/// The leaves of a converted forwarder: the form, `Value`, which the impl takes as its own.
struct FormLeaves;

impl Leaves for FormLeaves {
    fn leaf<'ty>(&self, ty: &'ty SwiftType) -> Option<&'ty str> {
        member_name(ty).filter(|name| *name == VALUE)
    }

    fn expanded(&self, _ty: &SwiftType) -> Option<&SwiftType> {
        None
    }

    fn holds(&self, ty: &SwiftType) -> bool {
        if self.leaf(ty).is_some() {
            return true;
        }
        let holds = |part: &SwiftType| self.holds(part);
        match ty {
            SwiftType::Named { arguments, .. } => arguments.iter().any(holds),
            SwiftType::Tuple(parts) | SwiftType::Opaque(parts) => parts.iter().any(holds),
            SwiftType::Metatype(inner) | SwiftType::Existential(inner) => holds(inner),
            SwiftType::Function {
                params,
                throws,
                output,
            } => params.iter().any(holds) || throws.as_deref().is_some_and(holds) || holds(output),
            SwiftType::Member {
                base, arguments, ..
            } => holds(base) || arguments.iter().any(holds),
            SwiftType::Conforming => false,
        }
    }

    fn crossed_leaf(&self, value: Expression, member: &str, toward: Toward) -> Expression {
        match toward {
            Toward::Impl => converted(value, impl_member(member)),
            Toward::Generic => converted(value, SwiftType::named(member, &[])),
        }
    }

    // A form's objects are the impl's own, which hold it as the impl does.
    fn crossed_object(
        &self,
        _value: Expression,
        _ty: &SwiftType,
        _toward: Toward,
    ) -> Option<Expression> {
        None
    }
}

/// Whether `ty` is the runtime's `MutRef`, a place lent to the requirement.
fn lent_place(ty: &SwiftType) -> Option<&SwiftType> {
    match ty {
        SwiftType::Named { path, arguments }
            if path.len() == 2
                && path.first().is_some_and(|first| first == "RydshiftMirror")
                && path.get(1).is_some_and(|last| last == "MutRef") =>
        {
            arguments.first()
        }
        SwiftType::Named { .. }
        | SwiftType::Member { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Opaque(_)
        | SwiftType::Metatype(_)
        | SwiftType::Existential(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming => None,
    }
}

/// The member of a converted forwarder that meets `requirement` by the impl's, or why it cannot.
fn converted_member(requirement: &SwiftFunction) -> Result<SwiftFunction, &'static str> {
    let leaves = FormLeaves;
    let mut statements = Vec::new();
    let mut deferred = Vec::new();
    let mut arguments = Vec::new();
    for param in &requirement.params {
        let name = Expression::name(&param.name);
        let lent = format!("{}_lent", param.name);
        let argument = if !leaves.holds(&param.ty) {
            if param.inout {
                Expression::InOut(Box::new(name))
            } else {
                name
            }
        } else if param.inout || lent_place(&param.ty).is_some() {
            // A place of the form is lent as a place of it crossed, crossed back as the call
            // ends.
            let (place, held) = match lent_place(&param.ty) {
                Some(held) if !param.inout => (name.clone().member("value"), held.clone()),
                Some(_) | None => (name.clone(), param.ty.clone()),
            };
            let toward = crossed(place.clone(), &held, &leaves, Toward::Impl)
                .flatten()
                .ok_or(NESTED)?;
            let lent_type = impl_type(&held, &leaves);
            statements.push(Statement::Var {
                name: lent.clone(),
                ty: Some(lent_type.clone()),
                value: Some(toward),
            });
            let back = crossed(Expression::name(&lent), &held, &leaves, Toward::Generic)
                .flatten()
                .ok_or(NESTED)?;
            deferred.push(Statement::Assign {
                target: place,
                value: back,
            });
            if param.inout {
                Expression::InOut(Box::new(Expression::name(&lent)))
            } else {
                let written = format!("{}_written", param.name);
                Expression::TypeName(Runtime::MutRef.ty(vec![lent_type.clone()])).call_with(vec![
                    Argument {
                        label: Some("get".to_owned()),
                        value: Expression::Closure {
                            params: Vec::new(),
                            throws: None,
                            output: lent_type.clone(),
                            body: vec![Statement::Return(Some(Expression::name(&lent)))],
                        },
                    },
                    Argument {
                        label: Some("set".to_owned()),
                        value: Expression::Closure {
                            params: vec![(written.clone(), lent_type)],
                            throws: None,
                            output: SwiftType::unit(),
                            body: vec![Statement::Assign {
                                target: Expression::name(&lent),
                                value: Expression::name(&written),
                            }],
                        },
                    },
                ])
            }
        } else {
            crossed(name, &param.ty, &leaves, Toward::Impl)
                .flatten()
                .ok_or(NESTED)?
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
    let given_back = if leaves.holds(&requirement.output) {
        crossed(called, &requirement.output, &leaves, Toward::Generic)
            .flatten()
            .ok_or(NESTED)?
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
    /// The witness at `form` of the trait of the crate's `symbol`, met by `caller`, the caller's
    /// impl at its form of the type: the module's converted forwarder of the trait.
    pub(crate) fn converted_forwarder(
        &self,
        symbol: SymbolId,
        caller: SwiftType,
        (form, item): (SwiftType, SwiftType),
        place: SpanId,
    ) -> Option<SwiftType> {
        let index = self.converted_forwarder_index(symbol, place)?;
        let mut path = paths::namespace(self.module);
        path.push(forwarder_name(index));
        Some(SwiftType::Named {
            path,
            arguments: vec![caller, form, item],
        })
    }

    /// The index of the module's converted forwarder of the trait `symbol`, declared the first
    /// time it is asked for.
    fn converted_forwarder_index(&self, symbol: SymbolId, place: SpanId) -> Option<usize> {
        if let Some(known) = self
            .converted_forwarders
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
        let index = {
            let mut forwarders = self.converted_forwarders.borrow_mut();
            forwarders.push((symbol, None));
            forwarders.len().saturating_sub(1)
        };
        let made = self.trait_scoped(trait_item, own, || {
            self.converted_forwarder_declaration(trait_item, (protocol, own), index, place)
        })?;
        let mut forwarders = self.converted_forwarders.borrow_mut();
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

    /// The converted forwarder of `trait_item`, whose protocol is `protocol` and whose own bound
    /// is at `own`, declared `index`th.
    fn converted_forwarder_declaration(
        &self,
        trait_item: &'ir Trait,
        (protocol, own): (SwiftType, usize),
        index: usize,
        place: SpanId,
    ) -> Option<Declaration> {
        let is_self = |ty: &Type| matches!(ty, Type::Parameter(param) if param.is_self);
        let form = SwiftType::named(FORM, &[]);
        let mut forwarded = Vec::new();
        for member in self.protocol_requirements(trait_item, own, place)? {
            match member {
                Declaration::AssociatedType {
                    name, requirements, ..
                } if name == VALUE => {
                    if !requirements.is_empty() {
                        return self.unsupported(
                            Some(place),
                            "a trait of the crate's whose protocol bounds its `Value`, as the bound of a trait object's method on a form of a type the caller holds otherwise",
                        );
                    }
                    forwarded.push(Declaration::TypeAlias {
                        name,
                        ty: form.clone(),
                    });
                }
                Declaration::AssociatedType { name, .. } => {
                    // The witness of a bound of the trait on `Self` is the bound's at the form;
                    // any other member is the impl's.
                    let on_self = trait_item
                        .generics
                        .bounds
                        .iter()
                        .enumerate()
                        .find(|(position, bound)| {
                            *position != own
                                && bound_member(*position) == name
                                && is_self(&bound.self_ty)
                        })
                        .map(|(_, bound)| bound);
                    let ty = match on_self {
                        Some(bound) => self.form_supertrait(bound, impl_member(&name), place)?,
                        None => impl_member(&name),
                    };
                    forwarded.push(Declaration::TypeAlias { name, ty });
                }
                Declaration::Function(requirement) => match converted_member(&requirement) {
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
                        "a trait of the crate's whose protocol requires other than types and functions, as the bound of a trait object's method on a form of a type the caller holds otherwise",
                    );
                }
            }
        }
        Some(Declaration::Witness {
            name: forwarder_name(index),
            generics: vec![
                Generic {
                    name: IMPL.to_owned(),
                    conforms: Some(protocol.clone()),
                },
                Generic {
                    name: FORM.to_owned(),
                    conforms: None,
                },
                Generic {
                    name: FORM_ITEM.to_owned(),
                    conforms: None,
                },
            ],
            conforms: vec![protocol],
            requirements: Vec::new(),
            members: forwarded,
        })
    }

    /// The witness at the forwarder's form of `bound`, a supertrait whose impl's witness, at the
    /// caller's form, is `caller`, as a bound on the impl's own iterator is
    /// (`handed/iterated/converted.rs`): the elements of an `AsRef<[T]>` are what the trait names
    /// them as, which names none of its parameters.
    fn form_supertrait(
        &self,
        bound: &TraitRef,
        caller: SwiftType,
        place: SpanId,
    ) -> Option<SwiftType> {
        let element = if bound.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            && let Some(Type::Slice(element)) = bound.arguments.first()
        {
            let mut named = Vec::new();
            element.collect_parameters(&mut named);
            if !named.is_empty() {
                return self.unsupported(
                    Some(place),
                    "an `AsRef<[T]>` supertrait of a trait of the crate's whose elements name its parameters, bounding a trait object's method on a form of a type the caller holds otherwise",
                );
            }
            Some(self.swift_type(element, Some(place))?)
        } else {
            None
        };
        let form = ImplForm {
            form: SwiftType::named(FORM, &[]),
            item: Some(SwiftType::named(FORM_ITEM, &[])),
        };
        self.form_witness(&form, (bound, &caller), element.as_ref(), place)
    }

    /// The converted forwarders the module declares.
    pub(crate) fn converted_forwarder_declarations(&self) -> Vec<Declaration> {
        self.converted_forwarders
            .take()
            .into_iter()
            .filter_map(|(_, made)| made)
            .collect()
    }
}
