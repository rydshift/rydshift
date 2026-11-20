//! A Rust type that conforms to a protocol of Swift's itself. Its extension declares an ordinary
//! conformance. A specialized impl, one under Rust-only bounds, or a value that needs reference
//! identity instead uses a nominal box nested in the impl's witness. Each form calls the impl's
//! method for every requirement. Generic code is bounded by the Swift protocol, so the trait has
//! no protocol of its own.

use rydshift_ir::body::Body;
use rydshift_ir::call::{ConstArgument, TraitId};
use rydshift_ir::host::swift::conformance::SwiftConformance;
use rydshift_ir::item::{Code, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::requirement::Conformer;
use super::requirement::apple;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::items::Placed;
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Expression, Param, Relation, Statement, Type as SwiftType};
use crate::types::parameter;

impl<'ir> SwiftCodegen<'ir> {
    /// Whether `implementation` needs the nominal conformer instead of a Swift extension.
    pub(crate) fn boxes_direct_conformer(&self, implementation: &'ir Impl) -> bool {
        // The type itself, for every value of each of its parameters: its type arguments are the
        // impl's own in order, and its const arguments distinct parameters.
        let own = if let Type::Adt(symbol, arguments, constants) = &implementation.self_ty
            && let Some(adt) = self.context.index.adt(*symbol)
        {
            arguments.len() == adt.generics.params.len()
                && implementation.generics.params.len() == arguments.len()
                && adt.generics.params.iter().zip(arguments).all(|(declared, given)| {
                    matches!(given, Type::Parameter(id) if parameter(id) == parameter(&declared.id))
                })
                && ConstArgument::distinct_parameters(constants)
        } else {
            false
        };
        let copied =
            |ty: &Type| {
                implementation.generics.bounds.iter().any(|bound| {
                    bound.trait_id == TraitId::Std(StdTrait::Copy) && bound.self_ty == *ty
                })
            };
        let boxed_for_bound = implementation.generics.bounds.iter().any(|bound| {
            self.witnessed(bound)
                && !match bound.trait_id {
                    TraitId::Std(StdTrait::Copy | StdTrait::Clone) => copied(&bound.self_ty),
                    TraitId::Std(_) | TraitId::User(_) => false,
                }
        });
        implementation.boxed_conformer || !own || boxed_for_bound
    }

    /// The extension that makes the type of `implementation`, an impl of a trait that stands for
    /// `conformance`'s protocol, conform to the protocol.
    pub(crate) fn direct_conformance(
        &self,
        implementation: &'ir Impl,
        conformance: &'ir SwiftConformance,
        place: SpanId,
    ) -> Option<DirectConformance> {
        // An extension may only declare the conformance of a type at all its own parameters.
        // Every other conformer uses the nominal box, which can hold any Rust type and witnesses.
        let mut witnesses = self.type_parameters(&implementation.generics);
        self.bound_witnesses(&implementation.generics, 0, place, &mut witnesses)?;
        let boxed = self.boxes_direct_conformer(implementation);
        let Some(witness_path) = self
            .context
            .index
            .witness(self.context.krate, implementation.symbol)
        else {
            self.error(place, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let witness_arguments = witnesses
            .generics
            .iter()
            .map(|generic| SwiftType::named(&generic.name, &[]))
            .collect();
        let conformer = Conformer {
            witness: SwiftType::Named {
                path: witness_path,
                arguments: witness_arguments,
            },
            value: if boxed {
                Expression::SelfValue.member("value")
            } else {
                Expression::SelfValue
            },
            builder: conformance.builder.as_ref(),
        };
        let mut members = Vec::new();
        for function in &implementation.functions {
            let Some(requirement) = self.requirement_of(function, conformance) else {
                self.error(
                    place,
                    "rydshift: a method of a conformance that is no requirement of its protocol",
                );
                return None;
            };
            // An island's method has no body here: its member calls the witness's binding.
            let empty;
            let (body, param_types): (&Body, Vec<&Type>) = match &function.code {
                Code::Body { params, body } => {
                    (body, params.iter().map(|param| &param.ty).collect())
                }
                Code::Island(island) => {
                    empty = Body::empty(place);
                    (
                        &empty,
                        island.params.iter().map(|param| &param.ty).collect(),
                    )
                }
            };
            let mut lowering = Lowering::new(self, body, function.symbol);
            members.push(lowering.requirement_member(
                function,
                &param_types,
                requirement,
                &conformer,
                place,
            )?);
        }
        let protocol = self.framework_type(&conformance.protocol, Some(place))?;
        if boxed {
            let value = self.swift_type(&implementation.self_ty, Some(place))?;
            let object = self.framework_type(
                &rydshift_ir::host::swift::SwiftPath {
                    module: "ObjectiveC".to_owned(),
                    names: vec!["NSObject".to_owned()],
                },
                Some(place),
            )?;
            let mut boxed_members = vec![
                Declaration::Stored {
                    name: "value".to_owned(),
                    ty: value.clone(),
                },
                Declaration::Initializer {
                    params: vec![Param {
                        escaping: true,
                        label: None,
                        name: "value".to_owned(),
                        ty: value,
                        inout: false,
                    }],
                    body: vec![
                        Statement::Assign {
                            target: Expression::SelfValue.member("value"),
                            value: Expression::name("value"),
                        },
                        Statement::Expression(Expression::SuperInit),
                    ],
                },
            ];
            let drops = self.drop_value(
                &implementation.self_ty,
                Expression::SelfValue.member("value"),
                place,
            )?;
            if !drops.is_empty() {
                boxed_members.push(Declaration::Deinit(vec![Statement::Expression(
                    apple("Boundary")
                        .member("entered")
                        .call(vec![Expression::Closure {
                            params: Vec::new(),
                            throws: Some(panics()),
                            output: SwiftType::unit(),
                            body: drops,
                        }]),
                )]));
            }
            boxed_members.extend(members);
            return Some(DirectConformance::Member(Declaration::Class {
                name: "Box".to_owned(),
                superclass: object,
                conforms: vec![protocol],
                members: boxed_members,
            }));
        }
        let Some(path) = self
            .context
            .index
            .type_path(self.context.krate, &implementation.self_ty)
        else {
            self.error(
                place,
                "rydshift: a conformance of a type the Swift back end cannot name",
            );
            return None;
        };
        Some(DirectConformance::Placed(Placed::FileScope(
            Declaration::Conformance {
                path,
                protocol,
                // What the witnesses' types are is the static members' own: the extension is bounded by
                // the conformances alone.
                requirements: witnesses
                    .requirements
                    .into_iter()
                    .filter(|requirement| matches!(requirement.relation, Relation::Conforms))
                    .collect(),
                members,
            },
        )))
    }
}

pub(crate) enum DirectConformance {
    Placed(Placed),
    Member(Declaration),
}
