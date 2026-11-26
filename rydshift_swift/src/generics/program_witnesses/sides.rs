//! The side a witness of another trait of a value of the program's takes a type its trait names
//! by: as it is where it holds none of the program's type, through what holds the value where it
//! is that type, and otherwise by a crossing the module declares, generic at each part of the type
//! that holds none of it and at the maker, so one declaration serves every type of its shape.

use std::cell::Cell;

use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::programs::ProgramCallable;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::traits::forwarder::IMPL;
use crate::items::traits::forwarder::nested::{ProgramLeaves, Toward, crossed, impl_type};
use crate::paths;
use crate::runtime::{ProgramName, Runtime, SideHolder, SideMember, SideOf};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Param, Statement,
    Type as SwiftType,
};

/// The generic parameter of a crossing that is what a value of the type is given back from.
const HOLDER: &str = "Holder";
/// The generic parameter of a crossing that makes the function of a new value.
const MAKING: &str = "Making";

/// How a witness takes a type its trait names.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Side {
    /// As the impl has it: it holds none of the program's type.
    AsIs,
    /// It is the program's type itself.
    Held,
    /// It holds the program's type inside another: the module's crossing at `path`, at each part
    /// that holds none of it.
    Crossed {
        path: Vec<String>,
        parts: Vec<SwiftType>,
    },
}

/// `ty`, which holds `program`, with `program` the crossing's `Value` and each part that holds
/// none of it a generic parameter of the crossing, gathered in `parts`.
fn shape(ty: &SwiftType, program: &SwiftType, parts: &mut Vec<SwiftType>) -> SwiftType {
    if ty == program {
        return SwiftType::named(VALUE, &[]);
    }
    if !holds(ty, program) {
        let name = format!("Part{}", parts.len());
        parts.push(ty.clone());
        return SwiftType::named(&name, &[]);
    }
    let each = |parts_of: &[SwiftType], parts: &mut Vec<SwiftType>| {
        parts_of
            .iter()
            .map(|part| shape(part, program, parts))
            .collect()
    };
    match ty {
        SwiftType::Named { path, arguments } => SwiftType::Named {
            path: path.clone(),
            arguments: each(arguments, parts),
        },
        SwiftType::Tuple(parts_of) => SwiftType::Tuple(each(parts_of, parts)),
        SwiftType::Opaque(parts_of) => SwiftType::Opaque(each(parts_of, parts)),
        SwiftType::Metatype(inner) => SwiftType::Metatype(Box::new(shape(inner, program, parts))),
        SwiftType::Existential(inner) => {
            SwiftType::Existential(Box::new(shape(inner, program, parts)))
        }
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params, parts),
            throws: throws.clone(),
            output: Box::new(shape(output, program, parts)),
        },
        SwiftType::Member {
            base,
            name,
            arguments,
        } => SwiftType::Member {
            base: Box::new(shape(base, program, parts)),
            name: name.clone(),
            arguments: each(arguments, parts),
        },
        SwiftType::Conforming => SwiftType::Conforming,
        SwiftType::Any => SwiftType::Any,
    }
}

/// Whether `ty` holds `program` anywhere in it.
fn holds(ty: &SwiftType, program: &SwiftType) -> bool {
    let holds_part = |part: &SwiftType| holds(part, program);
    ty == program
        || match ty {
            SwiftType::Named { arguments, .. } => arguments.iter().any(holds_part),
            SwiftType::Tuple(parts) | SwiftType::Opaque(parts) => parts.iter().any(holds_part),
            SwiftType::Metatype(inner) | SwiftType::Existential(inner) => holds_part(inner),
            SwiftType::Function {
                params,
                throws,
                output,
            } => {
                params.iter().any(holds_part)
                    || throws.as_deref().is_some_and(holds_part)
                    || holds_part(output)
            }
            SwiftType::Member {
                base, arguments, ..
            } => holds_part(base) || arguments.iter().any(holds_part),
            SwiftType::Conforming | SwiftType::Any => false,
        }
}

/// The name of the module's crossing it declared `index`th.
fn crossing_name(index: usize) -> String {
    format!("ProgramCrossed{index}")
}

/// The declaration of the crossing of `shape`, named `name`, with `count` parts.
fn crossing_declaration(name: String, shape: &SwiftType, count: usize) -> Option<Declaration> {
    let members = Vec::new();
    let leaves = ProgramLeaves {
        members: &members,
        holder: None,
    };
    let own_type = impl_type(shape, &leaves);
    let toward_impl = crossed(Expression::name("seen"), shape, &leaves, Toward::Impl)??;
    let toward_generic = crossed(Expression::name("own"), shape, &leaves, Toward::Generic)??;
    let mut generics = vec![
        Generic {
            name: HOLDER.to_owned(),
            conforms: None,
        },
        Generic {
            name: MAKING.to_owned(),
            conforms: Some(Runtime::Program(ProgramName::Making).ty(Vec::new())),
        },
    ];
    generics.extend((0..count).map(|index| Generic {
        name: format!("Part{index}"),
        conforms: None,
    }));
    let function = |name: &str, params: Vec<Param>, output: SwiftType, value| {
        Declaration::Function(SwiftFunction {
            name: name.to_owned(),
            is_static: true,
            generics: Vec::new(),
            params,
            throws: None,
            output,
            requirements: Vec::new(),
            body: Some(vec![Statement::Return(Some(value))]),
        })
    };
    let param = |label: Option<&str>, name: &str, ty: &str| Param {
        label: label.map(str::to_owned),
        name: name.to_owned(),
        ty: SwiftType::named(ty, &[]),
        inout: false,
        escaping: false,
    };
    Some(Declaration::Witness {
        name,
        generics,
        conforms: vec![Runtime::Program(ProgramName::Side).ty(Vec::new())],
        requirements: Vec::new(),
        members: vec![
            Declaration::TypeAlias {
                name: VALUE.to_owned(),
                ty: SwiftType::named(MAKING, &["Held"]),
            },
            Declaration::Witness {
                name: IMPL.to_owned(),
                generics: Vec::new(),
                conforms: Vec::new(),
                requirements: Vec::new(),
                members: vec![Declaration::TypeAlias {
                    name: VALUE.to_owned(),
                    ty: SwiftType::named(MAKING, &["Program"]),
                }],
            },
            Declaration::TypeAlias {
                name: "Own".to_owned(),
                ty: own_type,
            },
            Declaration::TypeAlias {
                name: "Seen".to_owned(),
                ty: shape.clone(),
            },
            function(
                "own",
                vec![param(None, "seen", "Seen")],
                SwiftType::named("Own", &[]),
                toward_impl,
            ),
            function(
                "seen",
                vec![
                    param(None, "own", "Own"),
                    param(Some("from"), "holder", HOLDER),
                ],
                SwiftType::named("Seen", &[]),
                toward_generic,
            ),
        ],
    })
}

impl SwiftCodegen<'_> {
    /// The side a witness of another trait of `program`'s value takes `ty` by, where `ty` is the
    /// type a side of it crosses.
    pub(crate) fn program_side(
        &self,
        program: &ProgramCallable,
        ty: &Type,
        span: SpanId,
    ) -> Option<Side> {
        if *ty == program.program {
            return Some(Side::Held);
        }
        let found = Cell::new(false);
        ty.replaced(&|part| {
            if *part == program.program {
                found.set(true);
            }
            None
        });
        if !found.get() {
            return Some(Side::AsIs);
        }
        let written = self.swift_type(ty, Some(span))?;
        let program_type = self.swift_type(&program.program, Some(span))?;
        let mut parts = Vec::new();
        let shaped = shape(&written, &program_type, &mut parts);
        let known = self
            .program_sides
            .borrow()
            .iter()
            .position(|(known, count, _)| *known == shaped && *count == parts.len());
        let index = match known {
            Some(index) => index,
            None => {
                let index = self.program_sides.borrow().len();
                let Some(declaration) =
                    crossing_declaration(crossing_name(index), &shaped, parts.len())
                else {
                    return self.unsupported(
                        Some(span),
                        "a value of the program's that generic code takes as a function, held inside a type nothing crosses, which a trait of it names",
                    );
                };
                self.program_sides
                    .borrow_mut()
                    .push((shaped, parts.len(), declaration));
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(crossing_name(index));
        Some(Side::Crossed { path, parts })
    }

    /// The sides a witness of `program`'s value takes the types `members` names by, as the impl
    /// `proof` selects gives or the trait's argument hands them.
    pub(crate) fn program_proof_sides(
        &self,
        program: &ProgramCallable,
        proof: &Proof,
        members: &[SideMember],
        span: SpanId,
    ) -> Option<Vec<Side>> {
        members
            .iter()
            .map(|member| {
                let ty = match member.of {
                    SideOf::Argument => proof.trait_ref.types().next(),
                    SideOf::Associated(associated) => {
                        self.impl_associated_reached(proof, associated)
                    }
                };
                match ty {
                    Some(ty) => self.program_side(program, ty, span),
                    None => Some(Side::AsIs),
                }
            })
            .collect()
    }

    /// The crossings the module declares.
    pub(crate) fn program_side_declarations(&self) -> Vec<Declaration> {
        self.program_sides
            .take()
            .into_iter()
            .map(|(_, _, declaration)| declaration)
            .collect()
    }
}

/// The type of the side `side` of a witness whose impl's witness is `own`, for the type `member`
/// names: a value of it given back from what holds the value, `held`, or from what `member` says,
/// in place of which the maker makes the function.
pub(crate) fn side_type(
    side: &Side,
    member: &SideMember,
    own: &SwiftType,
    held: &SwiftType,
    maker: &dyn Fn() -> Option<SwiftType>,
) -> Option<SwiftType> {
    let mut named = own.clone();
    for part in member.member {
        named = named.member(part, Vec::new());
    }
    let holder = match member.holder {
        SideHolder::Held => held.clone(),
        SideHolder::Nothing => SwiftType::unit(),
        SideHolder::IntoIter => own.clone().member("IntoIter", Vec::new()),
    };
    Some(match side {
        Side::AsIs => Runtime::Program(ProgramName::AsIs).ty(vec![holder, named]),
        Side::Held if member.holder == SideHolder::Held => {
            Runtime::Program(ProgramName::HeldSide).ty(vec![holder, named])
        }
        Side::Held => Runtime::Program(ProgramName::MadeSide).ty(vec![holder, maker()?]),
        Side::Crossed { path, parts } => {
            let mut arguments = vec![holder, maker()?];
            arguments.extend(parts.iter().cloned());
            SwiftType::Named {
                path: path.clone(),
                arguments,
            }
        }
    })
}
