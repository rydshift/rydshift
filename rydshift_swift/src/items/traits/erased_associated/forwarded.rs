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

use rydshift_ir::symbol::SymbolId;

use super::enums::ERASED;
use super::erasures::erasure;
use super::{erased_result, erased_value, placed};
use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::items::recast::recast;
use crate::runtime::MODULE;
use crate::swift::{
    Argument, Declaration, Expression, Function, Generic, Param, Requirement, Statement,
    Type as SwiftType,
};
use crate::witnesses::associated::{associated_bound_member, bound_member};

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

/// The enum a forwarding witness is: its name and what it is generic at, which an enum beside it
/// that is the witness of a supertrait or of a bound of an associated type its protocol names is
/// generic at too.
pub(super) struct Beside {
    pub(super) name: String,
    pub(super) generics: Vec<Generic>,
    pub(super) requirements: Vec<Requirement>,
}

impl Beside {
    /// The enum at its own generic parameters.
    fn ty(&self) -> SwiftType {
        SwiftType::Named {
            path: vec![self.name.clone()],
            arguments: self
                .generics
                .iter()
                .map(|generic| SwiftType::named(&generic.name, &[]))
                .collect(),
        }
    }

    /// The enum of the same parameters named `name`.
    fn sibling(&self, name: String) -> Beside {
        Beside {
            name,
            generics: self.generics.clone(),
            requirements: self.requirements.clone(),
        }
    }
}

/// What a forwarding witness declares, and the enums beside it that are the witnesses its
/// protocol names.
pub(super) struct Forwarding {
    pub(super) members: Vec<Declaration>,
    pub(super) beside: Vec<Declaration>,
}

/// The member of `beside`'s enum, a witness of `parent`, that gives `member`, the witness of
/// `protocol` the impl's witness names, as `name`: the impl's witness opened, and its own.
fn opening(
    name: &str,
    parent: &SwiftType,
    beside: &Beside,
    member: &str,
    protocol: &SwiftType,
) -> Declaration {
    let result = erased_result(protocol.clone());
    let open = Function {
        name: "opened".to_owned(),
        is_static: false,
        generics: vec![Generic {
            name: OPENED.to_owned(),
            conforms: Some(parent.clone()),
        }],
        params: vec![Param {
            label: None,
            name: "witness".to_owned(),
            ty: SwiftType::Metatype(Box::new(SwiftType::named(OPENED, &[]))),
            inout: false,
            escaping: true,
        }],
        throws: None,
        output: result.clone(),
        requirements: Vec::new(),
        body: Some(vec![Statement::Return(Some(Expression::Metatype(
            SwiftType::named(OPENED, &[member]),
        )))]),
    };
    Declaration::StaticComputed {
        name: name.to_owned(),
        ty: result,
        get: vec![
            Statement::Local(open),
            Statement::Return(Some(
                Expression::name("opened")
                    .call(vec![Expression::TypeName(beside.ty()).member(FORWARDED)]),
            )),
        ],
    }
}

impl SwiftCodegen<'_> {
    /// What the forwarding enum `beside` of `bound`, a bound by a trait of the crate's of
    /// `declaration`, whose protocol is `protocol`, declares: its associated types and each
    /// requirement, forwarded, beside the enums of the witnesses its protocol names.
    pub(super) fn forwarded_members(
        &self,
        declaration: &AssociatedTypeDeclaration,
        bound: &TraitRef,
        protocol: &SwiftType,
        beside: &Beside,
        place: SpanId,
    ) -> Option<Forwarding> {
        let TraitId::User(symbol) = bound.trait_id else {
            self.error(
                place,
                "rydshift: a forwarding enum of a bound by a trait of the standard library's",
            );
            return None;
        };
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
        let required =
            self.bound_requirements(&SwiftType::Conforming, &bound, &projections, place)?;
        // A value of the type itself is one generic code holds as `Any`.
        let mut fixed = vec![("Value".to_owned(), erased_value())];
        for requirement in required {
            if let SwiftType::Member { base, name, .. } = &requirement.left
                && **base == SwiftType::Conforming
                && name != "Value"
            {
                fixed.push((name.clone(), requirement.right));
            }
        }
        self.forwarding(symbol, protocol, &fixed, beside, place, &mut vec![symbol])
    }

    /// What the forwarding enum `beside` of the crate's trait `symbol`, whose protocol is
    /// `protocol`, declares where `fixed` gives some of its associated types, the rest `Any`.
    fn forwarding(
        &self,
        symbol: SymbolId,
        protocol: &SwiftType,
        fixed: &[(String, SwiftType)],
        beside: &Beside,
        place: SpanId,
        visiting: &mut Vec<SymbolId>,
    ) -> Option<Forwarding> {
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
        // The trait each witness the protocol names is of: a supertrait's, and a bound of an
        // associated type's.
        let mut witnessed: Vec<(String, TraitId)> = trait_item
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter(|(position, _)| *position != own)
            .map(|(position, bound)| (bound_member(position), bound.trait_id))
            .collect();
        for declaration in &trait_item.associated_types {
            let Some(name) = self.associated_name(&declaration.id) else {
                continue;
            };
            witnessed.extend(
                declaration
                    .bounds
                    .iter()
                    .enumerate()
                    .map(|(position, bound)| {
                        (associated_bound_member(&name, position), bound.trait_id)
                    }),
            );
        }
        let mut names = Vec::new();
        let mut aliases = Vec::new();
        for requirement in &requirements {
            if let Declaration::AssociatedType {
                name,
                conforms: None,
                ..
            } = requirement
            {
                let ty = fixed
                    .iter()
                    .find(|(known, _)| known == name)
                    .map_or_else(erased_value, |(_, ty)| ty.clone());
                names.push(name.clone());
                aliases.push((name.clone(), ty));
            }
        }
        let expanded = |ty: &SwiftType| {
            renamed_leaves(ty, &names, &|name: &str| {
                aliases
                    .iter()
                    .find(|(alias, _)| alias == name)
                    .map_or_else(erased_value, |(_, ty)| ty.clone())
            })
        };
        let mut members: Vec<Declaration> = aliases
            .iter()
            .map(|(name, ty)| Declaration::TypeAlias {
                name: name.clone(),
                ty: ty.clone(),
            })
            .collect();
        let mut enums = Vec::new();
        for requirement in &requirements {
            let Declaration::AssociatedType {
                name,
                conforms: Some(member_protocol),
                requirements: clauses,
                ..
            } = requirement
            else {
                continue;
            };
            // What the protocol asks of the witness's associated types, in the enum's terms.
            let base = SwiftType::named(name, &[]);
            let member_fixed: Vec<(String, SwiftType)> = clauses
                .iter()
                .filter_map(|clause| match &clause.left {
                    SwiftType::Member { base: of, name, .. } if **of == base => {
                        Some((name.clone(), expanded(&clause.right)))
                    }
                    SwiftType::Named { .. }
                    | SwiftType::Member { .. }
                    | SwiftType::Tuple(_)
                    | SwiftType::Metatype(_)
                    | SwiftType::Function { .. }
                    | SwiftType::Conforming
                    | SwiftType::Existential(_)
                    | SwiftType::Opaque(_) => None,
                })
                .collect();
            let member_beside = beside.sibling(format!("{}_{name}", beside.name));
            let trait_id = witnessed
                .iter()
                .find(|(known, _)| known == name)
                .map(|(_, trait_id)| *trait_id);
            let (conforms, mut declared, opened_as) = match (trait_id, trait_id.and_then(erasure)) {
                (Some(trait_id), Some(shape)) => {
                    // What the protocol fixes of the witness, by its path from it.
                    let fixed_at = |path: &[&str]| {
                        let wanted = path
                            .iter()
                            .fold(base.clone(), |ty, name| ty.member(name, Vec::new()));
                        clauses
                            .iter()
                            .find(|clause| clause.left == wanted)
                            .map(|clause| expanded(&clause.right))
                    };
                    if let Some(unmet) = shape.unmet(fixed_at) {
                        return self.unsupported(
                            Some(place),
                            &format!(
                                "a bound of an associated type generic over parameters of its own by a trait of the crate's whose protocol names a witness of `{trait_id:?}` {unmet}, reached through a type parameter"
                            ),
                        );
                    }
                    let found = |path: &[&str]| fixed_at(path).unwrap_or_else(erased_value);
                    let mut declared = vec![Declaration::TypeAlias {
                        name: "Value".to_owned(),
                        ty: found(&["Value"]),
                    }];
                    for name in shape.types {
                        declared.push(Declaration::TypeAlias {
                            name: (*name).to_owned(),
                            ty: found(&[name]),
                        });
                    }
                    for member in shape.members {
                        let mut arguments = vec![SwiftType::Conforming];
                        arguments
                            .extend(member.types.iter().map(|name| found(&[member.name, name])));
                        declared.push(Declaration::TypeAlias {
                            name: member.name.to_owned(),
                            ty: SwiftType::Named {
                                path: vec![MODULE.to_owned(), member.runtime.to_owned()],
                                arguments,
                            },
                        });
                    }
                    (
                        self.erased_protocol(member_protocol, place)?,
                        declared,
                        ERASED,
                    )
                }
                (Some(TraitId::User(inner)), None) if !visiting.contains(&inner) => {
                    visiting.push(inner);
                    let nested = self.forwarding(
                        inner,
                        member_protocol,
                        &member_fixed,
                        &member_beside,
                        place,
                        visiting,
                    );
                    visiting.pop();
                    let nested = nested?;
                    enums.extend(nested.beside);
                    (member_protocol.clone(), nested.members, FORWARDED)
                }
                (Some(_) | None, _) => {
                    return self.unsupported(
                        Some(place),
                        "a bound of an associated type generic over parameters of its own by a trait of the crate's whose protocol names the witness of a trait no erased witness forwards to, or of the trait itself again, reached through a type parameter",
                    );
                }
            };
            declared.push(opening(opened_as, protocol, beside, name, member_protocol));
            members.push(Declaration::TypeAlias {
                name: name.clone(),
                ty: member_beside.ty(),
            });
            enums.push(Declaration::Witness {
                name: member_beside.name.clone(),
                generics: member_beside.generics.clone(),
                conforms: vec![conforms],
                requirements: member_beside.requirements.clone(),
                members: declared,
            });
        }
        let at_opened = |ty: &SwiftType| {
            renamed_leaves(ty, &names, &|name: &str| SwiftType::named(OPENED, &[name]))
        };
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
                    "a bound of an associated type generic over parameters of its own by a trait of the crate's with a method that takes or gives a value of the trait's associated types in an object or a type of the crate's, reached through a type parameter",
                );
            };
            members.push(Declaration::Function(forwarded));
        }
        Some(Forwarding {
            members,
            beside: enums,
        })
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
