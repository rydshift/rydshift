//! The witness of a bound by a trait of the crate's of a value generic code holds as `Any`: an enum
//! that conforms to the trait's protocol itself, each of whose requirements opens the impl's
//! witness its `_erasedImpl` gives and calls the impl's, each value read back as the type the
//! impl's takes and what it gives made the enum's. The enum declares each associated type of the
//! protocol as the bound fixes it and `Any` otherwise, and the impl's agrees with it on every one
//! of them, where `Any` holds a value of the impl's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::item::AssociatedTypeDeclaration;
use rydshift_ir::symbol::SpanId;

use super::{erased_value, placed};
use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::items::recast::recast;
use crate::swift::{
    Argument, Declaration, Expression, Function, Generic, Param, Statement, Type as SwiftType,
};

/// The member of a forwarding enum that names the impl's witness.
pub(super) const FORWARDED: &str = "_erasedImpl";

/// The parameter of the local function each requirement opens the impl's witness as.
const OPENED: &str = "Opened";

/// `ty`, each of `names`, the associated types of a protocol, as `named` makes it.
fn renamed_leaves(
    ty: &SwiftType,
    names: &[String],
    named: &impl Fn(&str) -> SwiftType,
) -> SwiftType {
    let each = |parts: &[SwiftType]| -> Vec<SwiftType> {
        parts
            .iter()
            .map(|part| renamed_leaves(part, names, named))
            .collect()
    };
    match ty {
        SwiftType::Named { path, arguments } => match path.as_slice() {
            [name] if arguments.is_empty() && names.contains(name) => named(name),
            _ => SwiftType::Named {
                path: path.clone(),
                arguments: each(arguments),
            },
        },
        SwiftType::Member {
            base,
            name,
            arguments,
        } if **base == SwiftType::Conforming && arguments.is_empty() && names.contains(name) => {
            named(name)
        }
        SwiftType::Member {
            base,
            name,
            arguments,
        } => SwiftType::Member {
            base: Box::new(renamed_leaves(base, names, named)),
            name: name.clone(),
            arguments: each(arguments),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Metatype(inner) => {
            SwiftType::Metatype(Box::new(renamed_leaves(inner, names, named)))
        }
        SwiftType::Existential(inner) => {
            SwiftType::Existential(Box::new(renamed_leaves(inner, names, named)))
        }
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(renamed_leaves(output, names, named)),
        },
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Conforming => SwiftType::Conforming,
    }
}

/// Whether `ty` is an associated type of the opened witness.
fn opened(ty: &SwiftType) -> bool {
    matches!(ty, SwiftType::Named { path, .. } if path.first().is_some_and(|root| root == OPENED))
}

/// Whether the leaves `from` and `to` of a requirement's type are one an associated type of the
/// enum's and the other the opened witness's of the same, which Swift casts.
fn opened_leaf(from: &SwiftType, to: &SwiftType) -> bool {
    opened(from) || opened(to)
}

impl SwiftCodegen<'_> {
    /// The members of the forwarding enum of `bound`, a bound by a trait of the crate's of
    /// `declaration`, whose protocol is `protocol`: its associated types and each requirement,
    /// forwarded.
    pub(super) fn forwarded_members(
        &self,
        declaration: &AssociatedTypeDeclaration,
        bound: &TraitRef,
        protocol: &SwiftType,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let TraitId::User(symbol) = bound.trait_id else {
            self.error(
                place,
                "rydshift: a forwarding enum of a bound by a trait of the standard library's",
            );
            return None;
        };
        let Some((trait_item, own)) = self
            .context
            .index
            .trait_item(symbol)
            .and_then(|trait_item| Some((trait_item, own_bound(trait_item)?)))
        else {
            self.error(
                place,
                "rydshift: a bound by a trait the crate does not have",
            );
            return None;
        };
        let requirements = self.trait_scoped(trait_item, own, || {
            self.protocol_requirements(trait_item, own, place)
        })?;
        let own_params = &declaration.own_params;
        let bound = bound.map_types(|ty| placed(ty, own_params));
        let projections: Vec<ProjectionEquality> = declaration
            .projections
            .iter()
            .map(|equality| ProjectionEquality {
                projection: placed(&equality.projection, own_params),
                value: placed(&equality.value, own_params),
            })
            .collect();
        let fixed = self.bound_requirements(&SwiftType::Conforming, &bound, &projections, place)?;
        let mut names = Vec::new();
        let mut aliases = Vec::new();
        for requirement in &requirements {
            let Declaration::AssociatedType { name, conforms, .. } = requirement else {
                continue;
            };
            if conforms.is_some() {
                return self.unsupported(
                    Some(place),
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's whose protocol names the witness of a supertrait or of a bound of its own associated type, reached through a type parameter",
                );
            }
            let wanted = SwiftType::Conforming.member(name, Vec::new());
            let ty = fixed
                .iter()
                .find(|requirement| requirement.left == wanted)
                .map(|requirement| requirement.right.clone())
                .filter(|_| name != "Value")
                .unwrap_or_else(erased_value);
            names.push(name.clone());
            aliases.push((name.clone(), ty));
        }
        let expanded = |ty: &SwiftType| {
            renamed_leaves(ty, &names, &|name: &str| {
                aliases
                    .iter()
                    .find(|(alias, _)| alias == name)
                    .map_or_else(erased_value, |(_, ty)| ty.clone())
            })
        };
        let at_opened = |ty: &SwiftType| {
            renamed_leaves(ty, &names, &|name: &str| SwiftType::named(OPENED, &[name]))
        };
        let mut members: Vec<Declaration> = aliases
            .iter()
            .map(|(name, ty)| Declaration::TypeAlias {
                name: name.clone(),
                ty: ty.clone(),
            })
            .collect();
        for requirement in &requirements {
            let Declaration::Function(function) = requirement else {
                continue;
            };
            // A requirement whose own where-clause names the protocol's associated types asks
            // what the opened witness's are of what the call hands, which only the impl's agree
            // with.
            let names_associated = function.requirements.iter().any(|clause| {
                at_opened(&clause.left) != clause.left || at_opened(&clause.right) != clause.right
            });
            if names_associated {
                return self.unsupported(
                    Some(place),
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method whose where-clause names the trait's associated types, reached through a type parameter",
                );
            }
            let Some(forwarded) = forwarded_function(function, protocol, &expanded, &at_opened)
            else {
                return self.unsupported(
                    Some(place),
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method that takes or gives a value of the trait's associated types in a closure, an object or a type of the crate's, reached through a type parameter",
                );
            };
            members.push(Declaration::Function(forwarded));
        }
        Some(members)
    }
}

/// `function`, a requirement of `protocol`, with the body that opens the impl's witness and calls
/// its own: each parameter read back as `at_opened` writes its type, and what it gives made the
/// type `expanded` writes, the enum's. None where a value of the two crosses in no shape
/// `recast` makes.
fn forwarded_function(
    function: &Function,
    protocol: &SwiftType,
    expanded: &impl Fn(&SwiftType) -> SwiftType,
    at_opened: &impl Fn(&SwiftType) -> SwiftType,
) -> Option<Function> {
    let mut body = Vec::new();
    let mut arguments = Vec::new();
    for (position, param) in function.params.iter().enumerate() {
        let ours = expanded(&param.ty);
        let theirs = at_opened(&param.ty);
        let value = Expression::name(&param.name);
        let argument = if param.inout && ours != theirs {
            let held = format!("held{position}");
            body.push(Statement::Var {
                name: held.clone(),
                ty: Some(theirs.clone()),
                value: Some(recast(value.clone(), &ours, &theirs, &opened_leaf)?),
            });
            body.push(Statement::Defer(vec![Statement::Assign {
                target: value,
                value: recast(Expression::name(&held), &theirs, &ours, &opened_leaf)?,
            }]));
            Expression::InOut(Box::new(Expression::name(&held)))
        } else if param.inout {
            Expression::InOut(Box::new(value))
        } else {
            recast(value, &ours, &theirs, &opened_leaf)?
        };
        arguments.push(Argument {
            label: param.label.clone(),
            value: argument,
        });
    }
    let call = Expression::TypeName(SwiftType::named(OPENED, &[]))
        .member(&function.name)
        .call_with(arguments);
    let call = if function.throws.is_some() {
        call.tried()
    } else {
        call
    };
    let given_type = at_opened(&function.output);
    let ours = expanded(&function.output);
    if given_type == ours {
        body.push(Statement::Return(Some(call)));
    } else {
        body.push(Statement::Let {
            name: "given".to_owned(),
            ty: Some(given_type.clone()),
            value: Some(call),
        });
        body.push(Statement::Return(Some(recast(
            Expression::name("given"),
            &given_type,
            &ours,
            &opened_leaf,
        )?)));
    }
    let open = Function {
        name: "opened".to_owned(),
        is_static: false,
        generics: vec![Generic {
            name: OPENED.to_owned(),
            conforms: Some(protocol.clone()),
        }],
        params: vec![Param {
            label: None,
            name: "witness".to_owned(),
            ty: SwiftType::Metatype(Box::new(SwiftType::named(OPENED, &[]))),
            inout: false,
            escaping: true,
        }],
        throws: function.throws.clone(),
        output: function.output.clone(),
        requirements: Vec::new(),
        body: Some(body),
    };
    let opened_call = Expression::name("opened").call(vec![
        Expression::TypeName(SwiftType::Conforming).member(FORWARDED),
    ]);
    let opened_call = if function.throws.is_some() {
        opened_call.tried()
    } else {
        opened_call
    };
    Some(Function {
        body: Some(vec![
            Statement::Local(open),
            Statement::Return(Some(opened_call)),
        ]),
        ..function.clone()
    })
}
