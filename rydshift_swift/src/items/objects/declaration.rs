//! The existential protocol of a trait object and its witness-generic conformers.

mod formatting;
mod iterator;
mod support;
mod witness;

use std::collections::BTreeSet;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use self::support::{
    any_implementation, any_requirement, counted_receiver, drop_implementation, drop_requirement,
    format_implementation, format_requirement, format_witness, glue_type, iterator_requirement,
    receiver,
};
use super::shape::{
    Formatted, Inherited, ObjectMethod, ObjectShape, Receiver, fixing, inherited_object,
    opened_object,
};
use super::layout::{LAYOUT, LAYOUT_FIELD, layout_implementation, layout_requirement};
use super::shape::{Formatted, Inherited, ObjectMethod, ObjectShape, Receiver, fixing};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::inout::requirement_place;
use crate::items::names::shim_name;
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Literal, Param, Statement,
    Type as SwiftType,
};

const GLUE: &str = "glue";
const VALUE_FIELD: &str = "value";
/// The `Rc` of the object a method taking `self: Rc<Self>` is called through, and its type.
const COUNTED: &str = "counted";
const COUNTED_OBJECT: &str = "CountedObject";

#[derive(Clone, Copy)]
pub(super) enum Holder {
    Boxed,
    Placed,
    Lent,
}

fn param(name: &str, ty: SwiftType) -> Param {
    Param {
        escaping: true,
        label: None,
        name: name.to_owned(),
        ty,
        inout: false,
    }
}

fn witness_value(witness: &SwiftType) -> SwiftType {
    witness.clone().member(VALUE, Vec::new())
}

pub(super) fn object_method_name(trait_name: &str, method: &str) -> String {
    format!("{trait_name}_{method}")
}

fn format_method_name(formatted: Formatted) -> &'static str {
    match formatted {
        Formatted::Display => "Display_fmt",
        Formatted::Debug => "Debug_fmt",
    }
}

pub(super) struct Signature {
    pub(super) params: Vec<(SwiftType, bool)>,
    pub(super) output: SwiftType,
}

/// The object of `shape` that fixes each of its members at the Swift name of the member.
fn associated_parameters(shape: &ObjectShape<'_>) -> TraitObject {
    opened_object(shape.symbol, &shape.associated, |_, associated| {
        Type::Parameter(GenericParamId {
            index: 0,
            name: associated.name.clone(),
            is_self: false,
        })
    })
}

/// A holder of a trait object being declared: which one, the witness of the impl it calls, the
/// associated types the object fixes, and where it is reported.
#[derive(Clone, Copy)]
struct Conformer<'a> {
    holder: Holder,
    witness: &'a SwiftType,
    opened: &'a TraitObject,
    place: SpanId,
}

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn vtable_signature(
        &self,
        method: &ObjectMethod<'_>,
        shape: &ObjectShape<'_>,
        fixed: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<Signature> {
        let mut params = Vec::new();
        for (position, ty) in method.method.params.iter().enumerate().skip(1) {
            let passed = requirement_place(method.method, position);
            let fixed = fixing(passed.unwrap_or(ty), shape.symbol, &shape.associated, fixed);
            params.push((
                if passed.is_some() {
                    self.swift_inout_type(&fixed, span)?
                } else {
                    self.swift_type(&fixed, span)?
                },
                passed.is_some(),
            ));
        }
        if method.method.caller == RequirementCaller::Tracked {
            params.push((Runtime::Location.ty(Vec::new()), false));
        }
        let output = self.swift_type(
            &fixing(
                &method.method.output,
                shape.symbol,
                &shape.associated,
                fixed,
            ),
            span,
        )?;
        Some(Signature { params, output })
    }

    pub(super) fn object_declaration(&self, shape: &ObjectShape<'ir>) -> Option<Vec<Declaration>> {
        let span = self.symbol_span(shape.symbol);
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        let (_, namespace_name) = self.object_name(shape.symbol, span)?;
        let (_, protocol_name) = self.object_protocol_name(shape.symbol, span)?;
        let trait_name = self.symbol_name(shape.symbol)?;
        let opened = associated_parameters(shape);
        let object = self.object_type_of(&opened, span)?;
        let protocol =
            self.object_protocol_declaration(shape, protocol_name, &trait_name, &opened, place)?;
        let mut namespace_members = Vec::new();
        for holder in [Holder::Boxed, Holder::Placed, Holder::Lent] {
            namespace_members.push(self.object_conformer(shape, holder, &opened, place)?);
        }
        if shape.complete {
            namespace_members.push(self.object_witness_declaration(shape, span)?);
        }
        for formatted in &shape.formats {
            namespace_members.push(format_witness(*formatted, &object, shape));
        }
        Some(vec![
            protocol,
            Declaration::Namespace {
                name: namespace_name,
                members: namespace_members,
            },
        ])
    }

    fn object_protocol_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        name: String,
        trait_name: &str,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<Declaration> {
        let mut conforms = Vec::new();
        for supertrait in &shape.supertraits {
            if let Inherited::User(symbol) = supertrait.inherited {
                let inherited_shape = self.object_shape_at(symbol, Some(place))?;
                let trait_item = self.context.index.trait_item(shape.symbol)?;
                let inherited_object = inherited_object(
                    shape,
                    opened,
                    &inherited_shape,
                    &supertrait.trait_ref,
                    &trait_item.generics.projections,
                );
                let (mut path, protocol) = self.object_protocol_name(symbol, Some(place))?;
                path.push(protocol);
                conforms.push(SwiftType::Named {
                    path,
                    arguments: self.object_arguments(
                        &inherited_shape,
                        &inherited_object,
                        Some(place),
                    )?,
                });
            }
        }
        let mut members = shape
            .associated
            .iter()
            .map(|associated| Declaration::AssociatedType {
                name: associated.name.clone(),
                conforms: None,
                default: None,
                requirements: Vec::new(),
            })
            .collect::<Vec<_>>();
        for method in &shape.methods {
            let signature = self.vtable_signature(method, shape, opened, Some(place))?;
            let (generics, mut params) = counted_receiver(method.receiver);
            params.extend(
                signature
                    .params
                    .into_iter()
                    .enumerate()
                    .map(|(index, (ty, inout))| {
                        let mut parameter = param(&format!("param{index}"), ty);
                        parameter.inout = inout;
                        parameter
                    }),
            );
            let requirement = SwiftFunction {
                name: object_method_name(trait_name, &method.name),
                is_static: false,
                generics,
                params,
                throws: Some(panics()),
                output: signature.output,
                requirements: Vec::new(),
                body: None,
            };
            members.push(
                if matches!(method.receiver, Receiver::Mutable | Receiver::Boxed) {
                    Declaration::Mutating(requirement)
                } else {
                    Declaration::Function(requirement)
                },
            );
        }
        for formatted in &shape.formats {
            members.push(Declaration::Function(format_requirement(*formatted)));
        }
        if shape
            .supertraits
            .iter()
            .any(|supertrait| matches!(supertrait.inherited, Inherited::Any))
        {
            members.push(Declaration::Function(any_requirement()));
        }
        if let Some(item) = iterator::item(shape) {
            members.push(Declaration::Function(iterator_requirement(
                "borrowedIterator",
                &item.name,
            )));
            members.push(Declaration::Function(iterator_requirement(
                "owningIterator",
                &item.name,
            )));
        }
        members.push(Declaration::Function(drop_requirement()));
        members.push(Declaration::Function(layout_requirement()));
        Some(Declaration::Protocol {
            name,
            primary_associated: shape
                .associated
                .iter()
                .map(|associated| associated.name.clone())
                .collect(),
            conforms,
            members,
        })
    }

    fn object_conformer(
        &self,
        shape: &ObjectShape<'ir>,
        holder: Holder,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<Declaration> {
        let mut witness_name = "ObjectImplWitness".to_owned();
        while shape
            .associated
            .iter()
            .any(|associated| associated.name == witness_name)
        {
            witness_name.insert_str(0, "Object");
        }
        let witness = SwiftType::named(&witness_name, &[]);
        let value = witness_value(&witness);
        let stored = match holder {
            Holder::Boxed => Runtime::Box.ty(vec![value.clone()]),
            Holder::Placed => Runtime::MutRef.ty(vec![value.clone()]),
            Holder::Lent => value,
        };
        let mut members = vec![
            Declaration::Stored {
                name: VALUE_FIELD.to_owned(),
                ty: stored.clone(),
            },
            Declaration::Stored {
                name: GLUE.to_owned(),
                ty: glue_type(),
            },
            Declaration::Stored {
                name: LAYOUT_FIELD.to_owned(),
                ty: Runtime::RustLayout.ty(Vec::new()),
            },
            Declaration::Initializer {
                params: vec![
                    param(VALUE_FIELD, stored),
                    param(LAYOUT, Runtime::RustLayout.ty(Vec::new())),
                    param(GLUE, glue_type()),
                ],
                body: vec![
                    Statement::Assign {
                        target: Expression::SelfValue.member(VALUE_FIELD),
                        value: Expression::name(VALUE_FIELD),
                    },
                    Statement::Assign {
                        target: Expression::SelfValue.member(LAYOUT_FIELD),
                        value: Expression::name(LAYOUT),
                    },
                    Statement::Assign {
                        target: Expression::SelfValue.member(GLUE),
                        value: Expression::name(GLUE),
                    },
                ],
            },
        ];
        for associated in &shape.associated {
            let ty = associated
                .witness_path
                .iter()
                .fold(witness.clone(), |ty, member| ty.member(member, Vec::new()));
            members.push(Declaration::TypeAlias {
                name: associated.name.clone(),
                ty,
            });
        }
        let conformer = Conformer {
            holder,
            witness: &witness,
            opened,
            place,
        };
        self.conformer_members(shape, &conformer, &mut BTreeSet::new(), &mut members)?;
        members.push(Declaration::Function(drop_implementation()));
        members.push(Declaration::Function(layout_implementation()));
        let (_, protocol_name) = self.object_protocol_name(shape.symbol, Some(place))?;
        let name = match holder {
            Holder::Boxed => "Boxed",
            Holder::Placed => "Placed",
            Holder::Lent => "Lent",
        };
        Some(Declaration::GenericStruct {
            name: name.to_owned(),
            generics: vec![Generic {
                name: witness_name,
                conforms: Some(self.witness_protocol(TraitId::User(shape.symbol), place)?),
            }],
            conforms: vec![SwiftType::named(&protocol_name, &[])],
            requirements: Vec::new(),
            members,
        })
    }

    /// The members `conformer` declares for the methods, formatting and supertraits of `shape`,
    /// each once: a supertrait's method `seen` already holds is met by the one declared first.
    fn conformer_members(
        &self,
        shape: &ObjectShape<'ir>,
        conformer: &Conformer<'_>,
        seen: &mut BTreeSet<String>,
        members: &mut Vec<Declaration>,
    ) -> Option<()> {
        let Conformer {
            holder,
            witness,
            place,
            ..
        } = *conformer;
        let trait_name = self.symbol_name(shape.symbol)?;
        for method in &shape.methods {
            let name = object_method_name(&trait_name, &method.name);
            if !seen.insert(name) {
                continue;
            }
            members.push(Declaration::Function(self.conformer_method(
                shape,
                method,
                conformer,
                &trait_name,
            )?));
        }
        for formatted in &shape.formats {
            if !seen.insert(format_method_name(*formatted).to_owned()) {
                continue;
            }
            let inherited = self.format_witness_type(shape.symbol, *formatted, witness, place)?;
            members.push(Declaration::Function(format_implementation(
                *formatted, holder, inherited,
            )));
        }
        for supertrait in &shape.supertraits {
            let inherited_witness = witness.clone().member(&supertrait.witness, Vec::new());
            match supertrait.inherited {
                Inherited::User(symbol) => {
                    let inherited = self.object_shape_at(symbol, Some(place))?;
                    let trait_item = self.context.index.trait_item(shape.symbol)?;
                    let inherited_opened = inherited_object(
                        shape,
                        conformer.opened,
                        &inherited,
                        &supertrait.trait_ref,
                        &trait_item.generics.projections,
                    );
                    let inherited_conformer = Conformer {
                        holder,
                        witness: &inherited_witness,
                        opened: &inherited_opened,
                        place,
                    };
                    self.conformer_members(&inherited, &inherited_conformer, seen, members)?;
                }
                Inherited::Any if seen.insert("dynAny".to_owned()) => {
                    members.push(Declaration::Function(any_implementation(
                        holder,
                        inherited_witness,
                    )));
                }
                Inherited::Any => {}
                Inherited::Iterator => {
                    iterator::conformer_members(shape, holder, inherited_witness, seen, members)?
                }
            }
        }
        Some(())
    }

    fn conformer_method(
        &self,
        shape: &ObjectShape<'ir>,
        method: &ObjectMethod<'_>,
        conformer: &Conformer<'_>,
        trait_name: &str,
    ) -> Option<SwiftFunction> {
        let Conformer {
            holder,
            witness,
            opened,
            place,
        } = *conformer;
        let signature = self.vtable_signature(method, shape, opened, Some(place))?;
        let (generics, mut params) = counted_receiver(method.receiver);
        let mut arguments = Vec::new();
        for (index, (ty, inout)) in signature.params.into_iter().enumerate() {
            let name = format!("param{index}");
            let mut parameter = param(&name, ty);
            parameter.inout = inout;
            params.push(parameter);
            let value = Expression::name(&name);
            arguments.push(if inout {
                Expression::InOut(Box::new(value))
            } else {
                value
            });
        }
        let receiver = receiver(holder, method.receiver, witness_value(witness));
        let body = match receiver {
            Some(receiver) => {
                arguments.insert(0, receiver);
                let called = match method.method.caller {
                    RequirementCaller::ImplTracked => shim_name(&method.name),
                    RequirementCaller::Own | RequirementCaller::Tracked => method.name.clone(),
                };
                vec![Statement::Return(Some(
                    Expression::TypeName(witness.clone())
                        .member(&called)
                        .call(arguments)
                        .tried(),
                ))]
            }
            // Rust calls no method through an object that cannot hand it its receiver: one that
            // takes it mutably through a shared object, or a box through one not made of a box.
            None => vec![Statement::Expression(
                Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                    Literal::String(
                        "a method called through a trait object that cannot hand it its receiver"
                            .to_owned(),
                    ),
                )]),
            )],
        };
        Some(SwiftFunction {
            name: object_method_name(trait_name, &method.name),
            is_static: false,
            generics,
            params,
            throws: Some(panics()),
            output: signature.output,
            requirements: Vec::new(),
            body: Some(body),
        })
    }
}
