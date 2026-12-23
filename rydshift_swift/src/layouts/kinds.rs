//! The layouts a module hands on as types. Each layout it knows is a caseless enum of its own,
//! and each it composes of what it is handed (`ArgumentLayout::Composed`) a caseless enum generic
//! at the layouts of the atoms it reads, whose members compose theirs (`composer.rs`): all of a
//! layout where each atom's must be there, and of one an atom's may be missing from, only the
//! layout a hash map's or a vector's growth reads, missing where any atom's is.

use std::cell::RefCell;
use std::collections::BTreeSet;

use rydshift_ir::call::TypeIdentity;
use rydshift_ir::layout::recipe::LayoutRecipe;
use rydshift_ir::layout::{ComposedLayout, DiscriminantLayout, TypeLayout};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::IntType;

use super::Wanted;
use super::composer::{
    Composer, Parts, Read, atom_position, bound_name, canonical, flag, labelled, part_name,
    rust_layout, text,
};
use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{Declaration, Expression, Function, Generic, Literal, Statement, Type};
use crate::witnesses::names::type_id_value;

/// The name of the module's enum of the layout it knows at `index`.
fn known_name(index: usize) -> String {
    format!("_Layout{index}")
}

/// The name of the module's enum of the layout it composes at `index`.
fn composed_name(index: usize) -> String {
    format!("_Composed{index}")
}

/// A layout the module composes: its canonical recipe, what its identity is looked up by,
/// whether each atom's must be there, and the enum that composes it.
pub(crate) struct ComposedKind {
    recipe: LayoutRecipe,
    identity: Option<PartsIdentity>,
    wanted: Wanted,
    declaration: Declaration,
}

/// What a composed layout's identity is looked up by, of its enum's parts: its template, and
/// the position among them of each atom whose identity keys it.
#[derive(Clone, PartialEq)]
pub(super) struct PartsIdentity {
    template: TypeIdentity,
    parts: Vec<usize>,
}

/// What a layout's enum gives as its identity.
pub(super) enum IdentityMember {
    /// rustc's, which the module knows.
    Known(TypeIdentity),
    /// The program's table's, of its template and its parts' identities.
    Composed(PartsIdentity),
    /// None: no generic code reads it.
    Unread,
    /// What this reads.
    Read(Expression),
}

impl SwiftCodegen<'_> {
    /// The module's enum of the layout `known`, which it declares once.
    pub(crate) fn known_layout_kind(&self, known: &TypeLayout) -> Type {
        let mut layouts = self.known_layouts.borrow_mut();
        let index = layouts
            .iter()
            .position(|layout| layout == known)
            .unwrap_or_else(|| {
                layouts.push(known.clone());
                layouts.len().saturating_sub(1)
            });
        let mut path = paths::namespace(self.module);
        path.push(known_name(index));
        Type::Named {
            path,
            arguments: Vec::new(),
        }
    }

    /// The module's enum that composes `composed`, at the layouts of the atoms it reads as the
    /// code being generated holds them, and whether it is all of the layout, each atom's being
    /// there.
    pub(super) fn composed_layout_kind(
        &self,
        composed: &ComposedLayout,
        span: SpanId,
    ) -> Option<(Type, Wanted)> {
        let mut atoms = Vec::new();
        let shape = canonical(&composed.recipe, &mut atoms);
        let identity = composed.identity.as_ref().map(|identity| PartsIdentity {
            template: identity.template,
            parts: identity
                .atoms
                .iter()
                .map(|atom| atom_position(atom, &mut atoms))
                .collect(),
        });
        let held = atoms
            .iter()
            .map(|atom| self.held(atom, span))
            .collect::<Option<Vec<_>>>()?;
        let wanted = if held
            .iter()
            .all(|part| Self::held_wanted(part) == Wanted::Always)
        {
            Wanted::Always
        } else {
            Wanted::Possibly
        };
        if identity.is_some() && wanted == Wanted::Possibly {
            self.error(
                span,
                "rydshift: the identity of a composed type read of layouts that may be missing",
            );
            return None;
        }
        let arguments = held
            .into_iter()
            .map(|part| match wanted {
                Wanted::Always => self.held_layout_kind(part, span),
                Wanted::Possibly => Some(self.held_growth_kind(part)),
            })
            .collect::<Option<Vec<_>>>()?;
        let declared = self.composed_layouts.borrow().iter().position(|declared| {
            declared.recipe == shape && declared.identity == identity && declared.wanted == wanted
        });
        let index = match declared {
            Some(index) => index,
            None => {
                let name = composed_name(self.composed_layouts.borrow().len());
                let declaration = match wanted {
                    Wanted::Always => {
                        self.composed_enum(name, &shape, identity.clone(), atoms.len(), span)?
                    }
                    Wanted::Possibly => self.growth_enum(name, &shape, atoms.len(), span)?,
                };
                let mut composed = self.composed_layouts.borrow_mut();
                composed.push(ComposedKind {
                    recipe: shape,
                    identity,
                    wanted,
                    declaration,
                });
                composed.len().saturating_sub(1)
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(composed_name(index));
        Some((Type::Named { path, arguments }, wanted))
    }

    /// The enum `name` that composes all of `shape` of the layouts of its `parts` atoms, whose
    /// identity is looked up by `identity` where generic code reads it.
    fn composed_enum(
        &self,
        name: String,
        shape: &LayoutRecipe,
        identity: Option<PartsIdentity>,
        parts: usize,
        span: SpanId,
    ) -> Option<Declaration> {
        let composer = Composer {
            codegen: self,
            span,
            parts: Parts::Kinds,
            read_bound: RefCell::new(BTreeSet::new()),
        };
        let members = LayoutMembers {
            rust: composer.read(shape, Read::Rust)?,
            copy: composer.read(shape, Read::Copy)?,
            freeze: composer.read(shape, Read::Freeze)?,
            drop_free: composer.read(shape, Read::DropFree)?,
            name: composer.read(shape, Read::Name)?,
            identity: identity.map_or(IdentityMember::Unread, IdentityMember::Composed),
            discriminant: Runtime::DiscriminantLayout.value().member("zero"),
        };
        Some(layout_enum(
            name,
            part_generics(parts, Wanted::Always),
            members,
        ))
    }

    /// The enum `name` that composes the layout of `shape` a hash map's growth reads, of those of
    /// its `parts` atoms, which may be missing: it binds each, and is missing where one is.
    fn growth_enum(
        &self,
        name: String,
        shape: &LayoutRecipe,
        parts: usize,
        span: SpanId,
    ) -> Option<Declaration> {
        let composer = Composer {
            codegen: self,
            span,
            parts: Parts::Bound,
            read_bound: RefCell::new(BTreeSet::new()),
        };
        let mut body = vec![Statement::Return(Some(composer.read(shape, Read::Rust)?))];
        let read = composer.read_bound.take();
        for part in (0..parts).rev() {
            body = vec![Statement::IfCase {
                case: "some".to_owned(),
                bindings: vec![read.contains(&part).then(|| bound_name(part))],
                value: Expression::TypeName(Type::Named {
                    path: vec![part_name(part)],
                    arguments: Vec::new(),
                })
                .member("rust"),
                then: body,
            }];
        }
        body.push(Statement::Return(Some(Expression::Literal(Literal::Nil))));
        Some(Declaration::Witness {
            name,
            generics: part_generics(parts, Wanted::Possibly),
            conforms: vec![Runtime::Layout(LayoutName::TableItemsKind).ty(Vec::new())],
            requirements: Vec::new(),
            members: vec![Declaration::StaticComputed {
                name: "rust".to_owned(),
                ty: Type::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![Runtime::Layout(LayoutName::RustLayout).ty(Vec::new())],
                },
                get: body,
                set: None,
            }],
        })
    }

    /// The enums of the layouts this module knows and composes.
    pub(crate) fn layout_declarations(&self) -> Vec<Declaration> {
        let known = self
            .known_layouts
            .take()
            .into_iter()
            .enumerate()
            .map(|(index, known)| {
                let mut declaration = layout_enum(
                    known_name(index),
                    Vec::new(),
                    LayoutMembers {
                        rust: rust_layout(&known.memory),
                        copy: flag(known.copy),
                        freeze: flag(known.freeze),
                        drop_free: flag(known.drop_free),
                        name: text(&known.name),
                        identity: IdentityMember::Known(known.identity),
                        discriminant: discriminant_layout(&known.discriminant),
                    },
                );
                // An unsized type's is measured of the value, which holds the rest of it.
                if let (Some(measure), Declaration::Witness { members, .. }) =
                    (&known.measure, &mut declaration)
                    && let Some(measured) = self.measured_member(measure)
                {
                    members.push(measured);
                }
                declaration
            });
        let composed = self
            .composed_layouts
            .take()
            .into_iter()
            .map(|composed| composed.declaration);
        known
            .chain(composed)
            .chain(self.tabled_declarations())
            .chain(self.framed_declarations())
            .chain(self.row_declarations())
            .collect()
    }
}

/// The type parameters of a composed layout's enum of its `parts` atoms, `wanted` as each is.
pub(super) fn part_generics(parts: usize, wanted: Wanted) -> Vec<Generic> {
    (0..parts)
        .map(|part| Generic {
            name: part_name(part),
            conforms: Some(wanted.kind()),
        })
        .collect()
}

/// What a layout's enum gives: its runtime layout, whether it is `Copy` and `Freeze`, whether it
/// has no drop glue, its name, its identity, and its discriminant's layout.
pub(super) struct LayoutMembers {
    pub(super) rust: Expression,
    pub(super) copy: Expression,
    pub(super) freeze: Expression,
    pub(super) drop_free: Expression,
    pub(super) name: Expression,
    pub(super) identity: IdentityMember,
    pub(super) discriminant: Expression,
}

fn discriminant_layout(layout: &DiscriminantLayout) -> Expression {
    let kind = match layout.int {
        IntType::I8 => "i8",
        IntType::I16 => "i16",
        IntType::I32 => "i32",
        IntType::I64 => "i64",
        IntType::I128 => "i128",
        IntType::Isize => "isize",
        IntType::U8 => "u8",
        IntType::U16 => "u16",
        IntType::U32 => "u32",
        IntType::U64 => "u64",
        IntType::U128 => "u128",
        IntType::Usize => "usize",
    };
    let names = layout
        .variants
        .iter()
        .map(|variant| Expression::Literal(Literal::String(variant.name.clone())))
        .collect();
    let magnitudes = layout
        .variants
        .iter()
        .map(|variant| Expression::Typed {
            literal: Literal::Integer {
                magnitude: variant.magnitude,
                negative: false,
            },
            ty: Type::named("Swift", &["UInt128"]),
        })
        .collect();
    let negatives = layout
        .variants
        .iter()
        .map(|variant| Expression::Literal(Literal::Bool(variant.negative)))
        .collect();
    Runtime::DiscriminantLayout.value().call_with(vec![
        labelled(
            "kind",
            Expression::Literal(Literal::String(kind.to_owned())),
        ),
        labelled("names", Expression::Array(names)),
        labelled("magnitudes", Expression::Array(magnitudes)),
        labelled("negatives", Expression::Array(negatives)),
    ])
}

/// The identity of a composed layout's type: the program's table's, of its template and its
/// parts' identities.
fn composed_type_id(identity: &PartsIdentity) -> Expression {
    let atoms = identity
        .parts
        .iter()
        .map(|part| {
            Expression::TypeName(Type::Named {
                path: vec![part_name(*part)],
                arguments: Vec::new(),
            })
            .member("id")
            .call(Vec::new())
        })
        .collect();
    Expression::TypeName(Runtime::TypeId.ty(Vec::new()))
        .member("composed")
        .call(vec![
            type_id_value(identity.template),
            Expression::Array(atoms),
        ])
}

/// The caseless enum `name` of a layout, generic at `generics` where it is composed.
pub(super) fn layout_enum(
    name: String,
    generics: Vec<Generic>,
    members: LayoutMembers,
) -> Declaration {
    let returning = |value: Expression| vec![Statement::Return(Some(value))];
    Declaration::Witness {
        name,
        generics,
        conforms: vec![Runtime::Layout(LayoutName::TypeLayoutKind).ty(Vec::new())],
        requirements: Vec::new(),
        members: vec![
            Declaration::StaticComputed {
                name: "rust".to_owned(),
                ty: Runtime::Layout(LayoutName::RustLayout).ty(Vec::new()),
                get: returning(members.rust),
                set: None,
            },
            Declaration::StaticComputed {
                name: "layout".to_owned(),
                ty: Runtime::SortLayout.ty(Vec::new()),
                get: returning(Runtime::SortLayout.value().call_with(vec![
                    labelled("size", Expression::Name("rust".to_owned()).member("size")),
                    labelled("copy", members.copy),
                    labelled("freeze", members.freeze),
                ])),
                set: None,
            },
            Declaration::StaticComputed {
                name: "dropFree".to_owned(),
                ty: Type::named("Swift", &["Bool"]),
                get: returning(members.drop_free),
                set: None,
            },
            Declaration::StaticComputed {
                name: "discriminant".to_owned(),
                ty: Runtime::DiscriminantLayout.ty(Vec::new()),
                get: returning(members.discriminant),
                set: None,
            },
            Declaration::Function(Function {
                name: "name".to_owned(),
                is_static: true,
                generics: Vec::new(),
                params: Vec::new(),
                throws: None,
                output: Runtime::Str.ty(Vec::new()),
                requirements: Vec::new(),
                body: Some(returning(members.name)),
            }),
            Declaration::Function(Function {
                name: "id".to_owned(),
                is_static: true,
                generics: Vec::new(),
                params: Vec::new(),
                throws: None,
                output: Runtime::TypeId.ty(Vec::new()),
                requirements: Vec::new(),
                body: Some(match &members.identity {
                    IdentityMember::Known(identity) => returning(type_id_value(*identity)),
                    IdentityMember::Composed(identity) => returning(composed_type_id(identity)),
                    IdentityMember::Read(identity) => returning(identity.clone()),
                    // Generic code reads the identity of a composed type only where the site
                    // that composes it says so.
                    IdentityMember::Unread => vec![Statement::Expression(
                        Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                            Literal::String(
                                "rydshift: the identity of a composed type no generic code reads"
                                    .to_owned(),
                            ),
                        )]),
                    )],
                }),
            }),
        ],
    }
}
