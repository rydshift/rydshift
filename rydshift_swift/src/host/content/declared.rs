//! What a trait that stands for a protocol a type conforms to itself declares of what conforms: the
//! members of its own protocol, and the witnesses of the platform's own conformances, whose impls
//! are not translated. A requirement generic code calls is the platform's own of what conforms.

use rydshift_ir::body::Body;
use rydshift_ir::host::swift::Operand;
use rydshift_ir::host::swift::conformance::{SwiftConformance, SwiftRequirement};
use rydshift_ir::item::{CallerKind, RequirementCaller, Trait, TraitMethod};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CONTENT, Making, PARTS, Platform, content_function, content_of, made_by};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::drops::glues::{VALUE, drops_self};
use crate::host::conversion::Handing;
use crate::items::Placed;
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Generic, Param, Statement,
    Type as SwiftType,
};
use crate::witnesses::associated::associated_drop;

/// A witness of the platform's own conformance: what it is generic at and of, what conforms for a
/// value of that, as `made` makes it, and what drops the value.
struct Witness<'a> {
    platform: Platform,
    generics: Vec<Generic>,
    held: SwiftType,
    content: SwiftType,
    made: &'a dyn Fn(Making) -> Expression,
    drops: Vec<Statement>,
}

/// The value a witness makes its content of.
fn value() -> Expression {
    Expression::name("value")
}

/// `name: conforms`.
fn generic(name: &str, conforms: &SwiftType) -> Generic {
    Generic {
        name: name.to_owned(),
        conforms: Some(conforms.clone()),
    }
}

/// `name.Value`.
fn value_of(name: &str) -> SwiftType {
    SwiftType::named(name, &[]).member(VALUE, Vec::new())
}

/// `try witness._dropValue(value)`.
fn dropped(witness: &str, value: Expression) -> Statement {
    Statement::Expression(
        Expression::TypeName(SwiftType::named(witness, &[]))
            .member(&associated_drop(VALUE))
            .call(vec![value])
            .tried(),
    )
}

/// The argument a witness's drop is handed.
const DROPPED: &str = "param0";

impl<'ir> SwiftCodegen<'ir> {
    /// What the protocol of a trait that stands for `conformance`'s has beside its methods: what
    /// conforms, and what makes it of a value.
    pub(crate) fn content_members(
        &self,
        conformance: &SwiftConformance,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        self.uses_platform();
        let mut members = vec![Declaration::AssociatedType {
            name: CONTENT.to_owned(),
            conforms: Some(self.framework_type(&conformance.protocol, Some(place))?),
            default: None,
            requirements: Vec::new(),
        }];
        members.extend(Making::ALL.map(|making| {
            content_function(
                making,
                SwiftType::named(VALUE, &[]),
                SwiftType::named(CONTENT, &[]),
                None,
            )
        }));
        Some(members)
    }

    /// The witnesses of the platform's own conformances to the protocol `trait_item`, named `name`,
    /// stands for, whose own protocol has `members`: none where the protocol names what no type of
    /// the platform's says, a supertrait's witness.
    pub(crate) fn platform_witnesses(
        &self,
        trait_item: &'ir Trait,
        name: &str,
        conformance: &'ir SwiftConformance,
        members: &[Declaration],
        place: SpanId,
    ) -> Option<Vec<Placed>> {
        let named = |member: &Declaration| matches!(member, Declaration::AssociatedType { name, .. } if name != VALUE && name != CONTENT);
        if members.iter().any(named) {
            return Some(Vec::new());
        }
        let Some(path) = self
            .context
            .index
            .path(self.context.krate, trait_item.symbol)
        else {
            self.error(place, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        let protocol = SwiftType::Named {
            path,
            arguments: Vec::new(),
        };
        let witness = |declared: Witness<'_>| {
            let mut members = vec![
                Declaration::TypeAlias {
                    name: VALUE.to_owned(),
                    ty: declared.held.clone(),
                },
                Declaration::TypeAlias {
                    name: CONTENT.to_owned(),
                    ty: declared.content.clone(),
                },
            ];
            members.extend(Making::ALL.map(|making| {
                content_function(
                    making,
                    declared.held.clone(),
                    declared.content.clone(),
                    Some(vec![Statement::Return(Some((declared.made)(making)))]),
                )
            }));
            if drops_self(trait_item) {
                members.push(Declaration::Function(SwiftFunction {
                    name: associated_drop(VALUE),
                    is_static: true,
                    generics: Vec::new(),
                    params: vec![Param {
                        escaping: true,
                        label: None,
                        name: DROPPED.to_owned(),
                        ty: declared.held,
                        inout: false,
                    }],
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    requirements: Vec::new(),
                    body: Some(declared.drops),
                }));
            }
            for method in &trait_item.methods {
                let requirement = conformance
                    .requirements
                    .iter()
                    .find(|requirement| requirement.method == method.symbol);
                if let Some(requirement) = requirement
                    && self.declares_method(trait_item, method)
                {
                    members.extend(self.platform_requirement(
                        trait_item,
                        method,
                        requirement,
                        place,
                    )?);
                }
            }
            Some(Placed::Member(Declaration::Witness {
                name: declared.platform.witness(name),
                generics: declared.generics,
                conforms: vec![protocol.clone()],
                requirements: Vec::new(),
                members,
            }))
        };
        let held = || SwiftType::named("Held", &[]);
        let mut placed = vec![witness(Witness {
            platform: Platform::Itself,
            generics: vec![generic(
                "Held",
                &self.framework_type(&conformance.protocol, Some(place))?,
            )],
            held: held(),
            content: held(),
            made: &|_| value(),
            drops: Vec::new(),
        })?];
        let Some(builder) = &conformance.builder else {
            return Some(placed);
        };
        let empty = self.framework_type(&builder.empty, Some(place))?;
        placed.push(witness(Witness {
            platform: Platform::Empty,
            generics: Vec::new(),
            held: SwiftType::unit(),
            content: empty.clone(),
            made: &|_| Expression::TypeName(empty.clone()).call(Vec::new()),
            drops: Vec::new(),
        })?);
        let optional = |held: SwiftType| SwiftType::Named {
            path: vec!["Swift".to_owned(), "Optional".to_owned()],
            arguments: vec![held],
        };
        placed.push(witness(Witness {
            platform: Platform::Optional,
            generics: vec![generic("Held", &protocol)],
            held: optional(value_of("Held")),
            content: optional(content_of(held())),
            made: &|making| {
                value().member("map").call(vec![Expression::Closure {
                    params: vec![("held".to_owned(), value_of("Held"))],
                    throws: None,
                    output: content_of(held()),
                    body: vec![Statement::Return(Some(made_by(
                        held(),
                        making,
                        Expression::name("held"),
                    )))],
                }])
            },
            drops: vec![Statement::IfCase {
                case: "some".to_owned(),
                bindings: vec![Some("held".to_owned())],
                value: Expression::name(DROPPED),
                then: vec![dropped("Held", Expression::name("held"))],
            }],
        })?);
        for parts in 2..=PARTS {
            let names: Vec<String> = (0..parts).map(|part| format!("Part{part}")).collect();
            let content = self.framework_type_at(
                &builder.tuple,
                vec![SwiftType::Tuple(
                    names
                        .iter()
                        .map(|part| content_of(SwiftType::named(part, &[])))
                        .collect(),
                )],
                Some(place),
            )?;
            let tuple = self.framework_type(&builder.tuple, Some(place))?;
            let made = |making: Making| {
                Expression::TypeName(tuple.clone()).call(vec![Expression::Tuple(
                    names
                        .iter()
                        .enumerate()
                        .map(|(index, part)| {
                            made_by(
                                SwiftType::named(part, &[]),
                                making,
                                value().member(&index.to_string()),
                            )
                        })
                        .collect(),
                )])
            };
            placed.push(witness(Witness {
                platform: Platform::Tuple(parts),
                generics: names.iter().map(|part| generic(part, &protocol)).collect(),
                held: SwiftType::Tuple(names.iter().map(|part| value_of(part)).collect()),
                content,
                made: &made,
                drops: names
                    .iter()
                    .enumerate()
                    .map(|(index, part)| {
                        dropped(part, Expression::name(DROPPED).member(&index.to_string()))
                    })
                    .collect(),
            })?);
        }
        Some(placed)
    }

    /// The method `method` of `trait_item` in a witness of the platform's: `requirement`, of what
    /// conforms, handed Rust's values as the platform's. It tracks no caller, as the platform does
    /// not.
    fn platform_requirement(
        &self,
        trait_item: &'ir Trait,
        method: &'ir TraitMethod,
        requirement: &SwiftRequirement,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let Declaration::Function(mut declared) = self.requirement(method, trait_item)? else {
            self.error(
                place,
                "rydshift: a requirement of a trait that is no function",
            );
            return None;
        };
        if method.caller == RequirementCaller::ImplTracked {
            declared.params.pop();
        }
        let body = Body::empty(place);
        let mut lowering = Lowering::new(self, &body, method.symbol);
        let mut conformer = None;
        let mut handed = Vec::new();
        for ((operand, param), ty) in requirement
            .operands
            .iter()
            .zip(&declared.params)
            .zip(&method.params)
        {
            let value = Expression::name(&param.name);
            match operand {
                Operand::Conformer => {
                    conformer = Some(made_by(SwiftType::Conforming, Making::Lent, value));
                }
                Operand::Token => {}
                Operand::Argument { label, conversion } => handed.push(Argument {
                    label: label.clone(),
                    value: lowering.platform_value(conversion, value, ty, Handing::Entry, place)?,
                }),
                Operand::Receiver(_) => return lowering.no_receiver(place),
            }
        }
        let required = lowering.required_of(requirement, conformer, handed, place)?;
        declared.body = Some(if method.output == Type::Unit {
            vec![Statement::Expression(required)]
        } else {
            let given = lowering.fresh("given");
            let value = lowering.rust_value(
                &requirement.output,
                Expression::name(&given),
                &method.output,
                place,
            )?;
            vec![
                Statement::Let {
                    name: given,
                    ty: None,
                    value: Some(required),
                },
                Statement::Return(Some(value)),
            ]
        });
        let declared = self.isolated_requirement(method.symbol, Declaration::Function(declared));
        let mut members = self.caller_members(&declared, method.caller, CallerKind::Own)?;
        members.push(declared);
        Some(members)
    }
}
