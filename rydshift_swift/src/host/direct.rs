//! A Rust type that conforms to a protocol of Swift's itself. Its extension declares an ordinary
//! conformance. A specialized impl, one under Rust-only bounds, or a value that needs reference
//! identity instead uses a nominal box nested in the impl's witness. Each form calls the impl's
//! method for every requirement. Generic code is bounded by the Swift protocol, so the trait has
//! no protocol of its own.

use rydshift_ir::body::Body;
use rydshift_ir::call::{ConstArgument, TraitId};
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::host::swift::conformance::{RequirementAccess, SwiftConformance};
use rydshift_ir::item::{Code, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::requirement::Conformer;
use super::requirement::apple;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::drops::Glue;
use crate::generics::type_params;
use crate::items::Placed;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::{Declaration, Expression, Param, Relation, Statement, Type as SwiftType};
use crate::types::parameter;

/// The member of a box that is the value it conforms for.
const VALUE: &str = "value";

/// The member of a generic impl's box that drops its value.
pub(super) const DROPPING: &str = "dropping";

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
        !own || boxed_for_bound || self.conformer_drops(implementation)
    }

    /// Whether dropping a value of the type of `implementation` runs anything of Rust's, which
    /// Swift's copies do not: not what it holds that a `Copy` bound, or a bound by a protocol a
    /// type conforms to itself, already holds to dropping nothing.
    fn conformer_drops(&self, implementation: &'ir Impl) -> bool {
        // Any other parameter may hold what drops, as a future does.
        let held = implementation.self_ty.with_parameters(&|parameter| {
            Some(if self.dropless(implementation, parameter) {
                Type::Unit
            } else {
                Type::Host(Box::new(HostType::Swift(SwiftHostType::Pending {
                    output: Type::Unit,
                })))
            })
        });
        self.glue(&held) == Glue::Runs
    }

    /// Whether a bound of `implementation` holds its type parameter `parameter` to dropping
    /// nothing.
    fn dropless(&self, implementation: &Impl, parameter: &GenericParamId) -> bool {
        implementation.generics.bounds.iter().any(|bound| {
            matches!(&bound.self_ty, Type::Parameter(bounded) if bounded == parameter)
                && (bound.trait_id == TraitId::Std(StdTrait::Copy)
                    || self.direct_protocol(bound.trait_id).is_some())
        })
    }

    /// Whether the box of `implementation` is handed what drops its value: a generic impl's, whose
    /// type arguments alone say what that runs.
    pub(super) fn box_handed_drop(&self, implementation: &Impl) -> bool {
        type_params(&implementation.generics).any(|param| !self.dropless(implementation, &param.id))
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
        let mut witness_arguments: Vec<SwiftType> = witnesses
            .generics
            .iter()
            .filter(|generic| boxed || generic.conforms.is_none())
            .map(|generic| SwiftType::named(&generic.name, &[]))
            .collect();
        // An extension is handed no witness: each of its impl's is of a `Copy` type, which Swift
        // copies.
        if !boxed {
            for bound in &implementation.generics.bounds {
                if self.witnessed(bound) {
                    witness_arguments.push(
                        Runtime::Copied.ty(vec![self.swift_type(&bound.self_ty, Some(place))?]),
                    );
                }
            }
        }
        let conformer = Conformer {
            witness: SwiftType::Named {
                path: witness_path,
                arguments: witness_arguments,
            },
            value: if boxed {
                Expression::SelfValue.member(VALUE)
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
            if boxed && requirement.access == RequirementAccess::Initializer {
                self.error(
                    place,
                    "rydshift: the platform makes this conformer itself, and holds one that drops a value of Rust's, or is of one type at some of its arguments, in a box Rust makes",
                );
                return None;
            }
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
            let mut stored = vec![(VALUE, None, value.clone())];
            let drops = if self.box_handed_drop(implementation) {
                stored.push((
                    DROPPING,
                    Some(DROPPING.to_owned()),
                    SwiftType::Function {
                        params: vec![value],
                        throws: Some(Box::new(panic_type())),
                        output: Box::new(SwiftType::unit()),
                    },
                ));
                vec![Statement::Expression(
                    Expression::SelfValue
                        .member(DROPPING)
                        .call(vec![Expression::SelfValue.member(VALUE)])
                        .tried(),
                )]
            } else {
                self.drop_value(
                    &implementation.self_ty,
                    Expression::SelfValue.member(VALUE),
                    place,
                )?
            };
            let mut boxed_members: Vec<Declaration> = stored
                .iter()
                .map(|(name, _, ty)| Declaration::Stored {
                    name: (*name).to_owned(),
                    ty: ty.clone(),
                })
                .collect();
            let mut made: Vec<Statement> = stored
                .iter()
                .map(|(name, _, _)| Statement::Assign {
                    target: Expression::SelfValue.member(name),
                    value: Expression::name(name),
                })
                .collect();
            made.push(Statement::Expression(Expression::SuperInit));
            boxed_members.push(Declaration::Initializer {
                params: stored
                    .into_iter()
                    .map(|(name, label, ty)| Param {
                        escaping: true,
                        label,
                        name: name.to_owned(),
                        ty,
                        inout: false,
                    })
                    .collect(),
                body: made,
            });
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
