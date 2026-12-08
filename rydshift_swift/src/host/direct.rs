//! A Rust type that conforms to a protocol of Swift's itself. What conforms for a value is the value,
//! whose extension declares an ordinary conformance, or, where the impl is of the type at some of
//! its arguments, is handed anything generic code is handed, or Swift's copies would drop nothing
//! of what Rust does, a box nested in the impl's witness: a struct, since SwiftUI takes no class,
//! that holds the value and, where dropping it runs anything, what drops it once the platform lets
//! go of the last copy. Each calls the impl's method for every requirement.

use rydshift_ir::body::Body;
use rydshift_ir::call::ConstArgument;
use rydshift_ir::host::swift::SwiftPath;
use rydshift_ir::host::swift::conformance::{RequirementAccess, SwiftConformance};
use rydshift_ir::item::{Code, Impl};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::content::{CONTENT, Making, content_function};
use super::requirement::{Conformer, apple};
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::drops::Glue;
use crate::generics::type_params;
use crate::items::Placed;
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Declaration, Expression, Generic, Literal, Statement, Type as SwiftType,
};
use crate::types::parameter;

/// The box of an impl, in its witness.
const BOX: &str = "Box";

/// The member of a box that is the value it conforms for.
const VALUE: &str = "value";

/// The member of a box that drops its value once nothing holds it.
const RELEASE: &str = "release";

/// The framework whose views hold dynamic properties.
const SWIFT_UI: &str = "SwiftUI";

/// What an impl of a trait that stands for a protocol of Swift's has of it: what its witness
/// declares, and what is declared beside it.
pub(crate) struct DirectConformance {
    pub(crate) members: Vec<Declaration>,
    pub(crate) placed: Vec<Placed>,
}

impl<'ir> SwiftCodegen<'ir> {
    /// Whether what conforms for a value of the type of `implementation`, whose witness is generic
    /// at `generics`, is its box.
    fn boxes_direct_conformer(&self, implementation: &'ir Impl, generics: &[Generic]) -> bool {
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
        // An extension names the type's own parameters alone, and nothing its witness is handed.
        let handed = generics.len() > type_params(&implementation.generics).count();
        !own || handed || self.glue(&implementation.self_ty) == Glue::Runs
    }

    /// What `implementation`, an impl of a trait that stands for `conformance`'s protocol, whose
    /// witness is generic at `generics`, has of it, where the impl's bounds are in scope.
    pub(crate) fn direct_conformance(
        &self,
        implementation: &'ir Impl,
        conformance: &'ir SwiftConformance,
        generics: &[Generic],
        place: SpanId,
    ) -> Option<DirectConformance> {
        let boxed = self.boxes_direct_conformer(implementation, generics);
        let Some(witness) = self
            .context
            .index
            .witness(self.context.krate, implementation.symbol)
        else {
            self.error(place, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let held = self.swift_type(&implementation.self_ty, Some(place))?;
        let protocol = self.framework_type(&conformance.protocol, Some(place))?;
        let requirements = self.requirement_members(
            implementation,
            conformance,
            &Conformer {
                witness: SwiftType::Named {
                    path: witness.clone(),
                    arguments: generics
                        .iter()
                        .map(|generic| SwiftType::named(&generic.name, &[]))
                        .collect(),
                },
                value: if boxed {
                    Expression::SelfValue.member(VALUE)
                } else {
                    Expression::SelfValue
                },
                boxed,
            },
            place,
        )?;
        // A protocol of the main actor's is conformed to there, and any other wherever it is used.
        let on_main = conformance
            .requirements
            .iter()
            .any(|requirement| self.context.main_actor.requires_main(requirement.method));
        let conforming = |path: Vec<String>, protocol: SwiftType, members: Vec<Declaration>| {
            let extension = Declaration::Conformance {
                path,
                protocol,
                requirements: Vec::new(),
                members,
            };
            Placed::FileScope(if on_main {
                Declaration::MainActor(Box::new(extension))
            } else {
                extension
            })
        };
        if !boxed {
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
            let mut members = vec![Declaration::TypeAlias {
                name: CONTENT.to_owned(),
                ty: held.clone(),
            }];
            members.extend(Making::ALL.map(|making| {
                content_function(
                    making,
                    held.clone(),
                    held.clone(),
                    Some(vec![Statement::Return(Some(Expression::name(VALUE)))]),
                )
            }));
            return Some(DirectConformance {
                members,
                placed: vec![conforming(path, protocol, requirements)],
            });
        }
        let drops = self.drop_value(&implementation.self_ty, Expression::name("held"), place)?;
        let mut stored = vec![Declaration::Stored {
            name: VALUE.to_owned(),
            ty: held.clone(),
        }];
        if !drops.is_empty() {
            stored.push(Declaration::Stored {
                name: RELEASE.to_owned(),
                ty: SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![SwiftType::named(super::APPLE, &["Release"])],
                },
            });
        }
        let boxes = SwiftType::named(BOX, &[]);
        // A value lent is its owner's to drop.
        let made = |making: Making| {
            let mut arguments = vec![Argument {
                label: Some(VALUE.to_owned()),
                value: Expression::name(VALUE),
            }];
            if !drops.is_empty() {
                arguments.push(Argument {
                    label: Some(RELEASE.to_owned()),
                    value: match making {
                        Making::Moved => apple("Release").call(vec![
                            Expression::name(VALUE),
                            Expression::Closure {
                                params: vec![("held".to_owned(), held.clone())],
                                throws: Some(panics()),
                                output: SwiftType::unit(),
                                body: drops.clone(),
                            }
                            .contextual(),
                        ]),
                        Making::Lent => Expression::Literal(Literal::Nil),
                    },
                });
            }
            content_function(
                making,
                held.clone(),
                boxes.clone(),
                Some(vec![Statement::Return(Some(
                    Expression::TypeName(boxes.clone()).call_with(arguments),
                ))]),
            )
        };
        let mut path = witness;
        path.push(BOX.to_owned());
        let mut placed = vec![conforming(path, protocol, requirements)];
        placed.extend(self.dynamic_property(implementation, conformance, place)?);
        let mut members = vec![
            Declaration::Struct {
                name: BOX.to_owned(),
                generics: Vec::new(),
                conforms: Vec::new(),
                requirements: Vec::new(),
                members: stored,
            },
            Declaration::TypeAlias {
                name: CONTENT.to_owned(),
                ty: boxes.clone(),
            },
        ];
        members.extend(Making::ALL.map(made));
        Some(DirectConformance { members, placed })
    }

    /// The member that meets each requirement `implementation` writes, on `conformer`.
    fn requirement_members(
        &self,
        implementation: &'ir Impl,
        conformance: &'ir SwiftConformance,
        conformer: &Conformer,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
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
                Code::Declared { .. } => {
                    self.error(place, "rydshift: a function of a linked crate declared without its body; this is a bug in rydshift");
                    return None;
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
                conformer,
                place,
            )?);
        }
        Some(members)
    }

    /// The conformance by which SwiftUI finds the state a boxed value of the type of
    /// `implementation` holds, which it looks for in a view and in the dynamic properties of one:
    /// of the first impl that boxes the type, where its protocol is SwiftUI's.
    fn dynamic_property(
        &self,
        implementation: &'ir Impl,
        conformance: &SwiftConformance,
        place: SpanId,
    ) -> Option<Option<Placed>> {
        let Type::Adt(adt, _, _) = &implementation.self_ty else {
            return Some(None);
        };
        let first = self.context.index.impls().find(|candidate| {
            matches!(&candidate.self_ty, Type::Adt(symbol, _, _) if symbol == adt)
                && candidate.trait_ref.as_ref().is_some_and(|trait_ref| {
                    matches!(trait_ref.trait_id, rydshift_ir::call::TraitId::User(symbol)
                        if self.direct_conformance_of(symbol).is_some_and(|found| found.protocol.module == SWIFT_UI))
                })
        });
        if conformance.protocol.module != SWIFT_UI
            || first.is_none_or(|first| first.symbol != implementation.symbol)
        {
            return Some(None);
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
        let protocol = self.framework_type(
            &SwiftPath {
                module: SWIFT_UI.to_owned(),
                names: vec!["DynamicProperty".to_owned()],
            },
            Some(place),
        )?;
        Some(Some(Placed::FileScope(Declaration::Conformance {
            path,
            protocol,
            requirements: Vec::new(),
            members: Vec::new(),
        })))
    }
}

/// Whether the platform makes a value by `access`.
pub(super) fn makes(access: RequirementAccess) -> bool {
    match access {
        RequirementAccess::Initializer => true,
        RequirementAccess::Method | RequirementAccess::Property => false,
    }
}
