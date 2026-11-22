//! The existential protocol of a trait object and its witness-generic conformers.

mod bounded;
pub(crate) mod crossed;
mod erased;
mod formatting;
mod iterator;
mod members;
mod std_witnesses;
mod supertraits;
mod support;
mod viewed;
mod witness;

use std::collections::BTreeSet;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use self::std_witnesses::{any_witness, error_witness, format_witness};
use self::support::{
    ObjectIterator, any_requirement, counted_receiver, drop_implementation, drop_requirement,
    error_source_requirement, format_requirement, glue_type, iterator_requirement,
};
use super::callables::callable_requirement;
use super::layout::{LAYOUT, LAYOUT_FIELD, layout_implementation, layout_requirement};
use super::shape::{
    Formatted, Inherited, ObjectMember, ObjectMethod, ObjectShape, fixing, inherited_object,
    opened_object,
};
use super::standard_kinds::Standard;
use super::viewed::{ReachedStandard, ViewForm};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::inout::requirement_place;
use crate::runtime::thrown::panics;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Relation, Requirement,
    Statement, Type as SwiftType,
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
            owner: None,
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
    /// The `PartialOrd` supertraits the object views the value as, whose `PartialEq` impl the
    /// conformer is generic at.
    implied: &'a [ReachedStandard],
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
            params.push((
                self.object_member_type(
                    shape,
                    passed.unwrap_or(ty),
                    fixed,
                    passed.is_some(),
                    span,
                )?,
                passed.is_some(),
            ));
        }
        if method.method.caller == RequirementCaller::Tracked {
            params.push((Runtime::Location.ty(Vec::new()), false));
        }
        let output = self.object_member_type(shape, &method.method.output, fixed, false, span)?;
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
            namespace_members.extend(self.supertrait_witnesses(shape, place)?);
        }
        for formatted in &shape.formats {
            namespace_members.push(format_witness(*formatted, &object, shape));
        }
        namespace_members.extend(self.iterator_view(shape, &object, &opened, place)?);
        namespace_members.extend(self.object_views(shape, &object, &opened, place)?);
        if shape.errors {
            namespace_members.push(error_witness(&object, shape));
        }
        if self.object_holds_any(shape) {
            namespace_members.push(any_witness(&object, shape));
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
        let mut requirements = Vec::new();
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
                    self.context
                        .index
                        .trait_item(symbol)
                        .map_or(&[][..], |inherited_trait| {
                            &inherited_trait.generics.projections
                        }),
                );
                let (mut path, protocol) = self.object_protocol_name(symbol, Some(place))?;
                path.push(protocol);
                // A protocol's inheritance names none of its own associated types: what the
                // refined protocol's are is its `where` clause, and one of the same name is the
                // same associated type already.
                let arguments =
                    self.object_arguments(&inherited_shape, &inherited_object, Some(place))?;
                for (associated, argument) in inherited_shape.associated.iter().zip(arguments) {
                    let named = SwiftType::named(&associated.name, &[]);
                    if argument != named {
                        requirements.push(Requirement {
                            left: named,
                            relation: Relation::Same,
                            right: argument,
                        });
                    }
                }
                conforms.push(SwiftType::Named {
                    path,
                    arguments: Vec::new(),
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
            if method.bounded {
                let trait_item = self.context.index.trait_item(shape.symbol)?;
                members.push(Declaration::Function(
                    self.bounded_object_requirement(method, trait_item, trait_name, place)?,
                ));
                continue;
            }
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
            // Every holder reaches what it holds through a reference, so no requirement
            // changes the holder itself.
            members.push(Declaration::Function(requirement));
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
        if shape
            .supertraits
            .iter()
            .any(|supertrait| matches!(supertrait.inherited, Inherited::Error))
        {
            members.push(Declaration::Function(error_source_requirement()));
        }
        for callable in &shape.callables {
            let function = fixing(&callable.function, shape.symbol, &shape.associated, opened);
            members.push(Declaration::Function(SwiftFunction {
                name: callable_requirement(trait_name, &callable.witness),
                is_static: false,
                generics: Vec::new(),
                params: Vec::new(),
                throws: None,
                output: self.swift_type(&function, Some(place))?,
                requirements: Vec::new(),
                body: None,
            }));
        }
        for supertrait in &shape.supertraits {
            if let Inherited::Standard(standard) = supertrait.inherited {
                for form in [ViewForm::Fixed, ViewForm::Erased] {
                    members.extend(
                        self.viewed_requirement_declaration(
                            shape, supertrait, standard, opened, form, place,
                        )?
                        .map(Declaration::Function),
                    );
                }
            }
        }
        if let Some(item) = iterator::item(shape) {
            for made_iterator in ObjectIterator::ALL {
                members.push(Declaration::Function(iterator_requirement(
                    made_iterator.member(),
                    &item.name,
                )));
            }
        }
        members.push(Declaration::Function(drop_requirement()));
        members.push(Declaration::Function(layout_requirement()));
        conforms.push(Runtime::Layout(LayoutName::DynamicLayout).ty(Vec::new()));
        Some(Declaration::Protocol {
            name,
            primary_associated: shape
                .associated
                .iter()
                .map(|associated| associated.name.clone())
                .collect(),
            conforms,
            requirements,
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
                ty: Runtime::Layout(LayoutName::RustLayout).ty(Vec::new()),
            },
            Declaration::Initializer {
                params: vec![
                    param(VALUE_FIELD, stored),
                    param(
                        LAYOUT,
                        Runtime::Layout(LayoutName::RustLayout).ty(Vec::new()),
                    ),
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
        // The function of each function supertrait, which the object is made with.
        for callable in self.reached_callables(shape, opened, place)? {
            let ty = self.swift_type(&callable.function, Some(place))?;
            members.push(Declaration::Stored {
                name: callable.field(),
                ty: ty.clone(),
            });
            for member in &mut members {
                if let Declaration::Initializer { params, body } = member {
                    params.push(param(&callable.field(), ty.clone()));
                    body.push(Statement::Assign {
                        target: Expression::SelfValue.member(&callable.field()),
                        value: Expression::name(&callable.field()),
                    });
                }
            }
        }
        // A parameter the trait takes as a function is what its protocol writes, which the impl's
        // bounds give of it whatever the impl fixes it at.
        let erased_parameters = self.erased_trait_parameters(shape);
        for associated in &shape.associated {
            let ty = match &associated.id {
                ObjectMember::Parameter(_, parameter) if erased_parameters.contains(parameter) => {
                    self.in_trait_scope(shape, || {
                        self.swift_type(&Type::Parameter(parameter.clone()), Some(place))
                    })?
                }
                ObjectMember::Parameter(..) | ObjectMember::Associated(_) => associated
                    .witness_path
                    .iter()
                    .fold(witness.clone(), |ty, member| ty.member(member, Vec::new())),
            };
            members.push(Declaration::TypeAlias {
                name: associated.name.clone(),
                ty,
            });
        }
        let implied: Vec<ReachedStandard> = self
            .reached_standards(shape, opened, place)?
            .into_iter()
            .filter(|reached| reached.standard == Standard::PartialOrd)
            .collect();
        let mut generics = vec![Generic {
            name: witness_name.clone(),
            conforms: Some(self.witness_protocol(TraitId::User(shape.symbol), place)?),
        }];
        let mut requirements: Vec<Requirement> = self
            .exact_iterator_requirement(shape, &witness)
            .into_iter()
            .collect();
        for reached in &implied {
            let equality = SwiftType::named(&reached.implied_equality(), &[]);
            generics.push(Generic {
                name: reached.implied_equality(),
                conforms: Some(Runtime::PartialEqWitness.ty(Vec::new())),
            });
            requirements.push(Requirement {
                left: equality.clone().member(VALUE, Vec::new()),
                relation: Relation::Same,
                right: witness_value(&witness),
            });
            let Some(other) = reached.object.arguments.first() else {
                self.error(
                    place,
                    "rydshift: a view's trait object without what it views as",
                );
                return None;
            };
            requirements.push(Requirement {
                left: equality.member("Other", Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(other, Some(place))?,
            });
        }
        let conformer = Conformer {
            holder,
            witness: &witness,
            opened,
            place,
            implied: &implied,
        };
        self.conformer_members(shape, &conformer, &mut BTreeSet::new(), &mut members)?;
        self.iterator_members(shape, holder, &witness, &mut members)?;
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
            generics,
            conforms: vec![SwiftType::named(&protocol_name, &[])],
            requirements,
            members,
        })
    }
}
