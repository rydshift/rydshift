//! The layouts a module hands on as types. Each layout it knows is a caseless enum of its own,
//! and each it composes of what it is handed (`ArgumentLayout::Composed`) a caseless enum generic
//! at the layouts of the atoms it reads, whose members compose theirs (`composer.rs`): all of a
//! layout where each atom's must be there, and of one an atom's may be missing from, only the
//! layout a hash map's or a vector's growth reads, missing where any atom's is.

use std::cell::RefCell;
use std::collections::BTreeSet;

use rydshift_ir::call::TypeIdentity;
use rydshift_ir::layout::recipe::LayoutRecipe;
use rydshift_ir::layout::{DiscriminantLayout, TypeLayout};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::IntType;

use super::Wanted;
use super::composer::{
    Composer, Parts, Read, bound_name, canonical, flag, labelled, part_name, rust_layout, text,
};
use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::Runtime;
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

/// A layout the module composes: its canonical recipe, whether each atom's must be there, and
/// the enum that composes it.
pub(crate) struct ComposedLayout {
    recipe: LayoutRecipe,
    wanted: Wanted,
    declaration: Declaration,
}

impl SwiftCodegen<'_> {
    /// The module's enum of the layout `known`, which it declares once.
    pub(super) fn known_layout_kind(&self, known: &TypeLayout) -> Type {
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

    /// The module's enum that composes `recipe`, at the layouts of the atoms it reads as the code
    /// being generated holds them, and whether it is all of the layout, each atom's being there.
    pub(super) fn composed_layout_kind(
        &self,
        recipe: &LayoutRecipe,
        span: SpanId,
    ) -> Option<(Type, Wanted)> {
        let mut atoms = Vec::new();
        let shape = canonical(recipe, &mut atoms);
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
        let arguments = held
            .into_iter()
            .map(|part| match wanted {
                Wanted::Always => self.held_layout_kind(part, span),
                Wanted::Possibly => Some(self.held_growth_kind(part)),
            })
            .collect::<Option<Vec<_>>>()?;
        let declared = self
            .composed_layouts
            .borrow()
            .iter()
            .position(|composed| composed.recipe == shape && composed.wanted == wanted);
        let index = match declared {
            Some(index) => index,
            None => {
                let name = composed_name(self.composed_layouts.borrow().len());
                let declaration = match wanted {
                    Wanted::Always => self.composed_enum(name, &shape, atoms.len(), span)?,
                    Wanted::Possibly => self.growth_enum(name, &shape, atoms.len(), span)?,
                };
                let mut composed = self.composed_layouts.borrow_mut();
                composed.push(ComposedLayout {
                    recipe: shape,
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

    /// The enum `name` that composes all of `shape` of the layouts of its `parts` atoms.
    fn composed_enum(
        &self,
        name: String,
        shape: &LayoutRecipe,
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
            name: composer.read(shape, Read::Name)?,
            identity: None,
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
            conforms: vec![Runtime::TableItemsKind.ty(Vec::new())],
            requirements: Vec::new(),
            members: vec![Declaration::StaticComputed {
                name: "rust".to_owned(),
                ty: Type::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![Runtime::RustLayout.ty(Vec::new())],
                },
                get: body,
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
                layout_enum(
                    known_name(index),
                    Vec::new(),
                    LayoutMembers {
                        rust: rust_layout(&known.memory),
                        copy: flag(known.copy),
                        freeze: flag(known.freeze),
                        name: text(&known.name),
                        identity: Some(known.identity),
                        discriminant: discriminant_layout(&known.discriminant),
                    },
                )
            });
        let composed = self
            .composed_layouts
            .take()
            .into_iter()
            .map(|composed| composed.declaration);
        known.chain(composed).collect()
    }
}

/// The type parameters of a composed layout's enum of its `parts` atoms, `wanted` as each is.
fn part_generics(parts: usize, wanted: Wanted) -> Vec<Generic> {
    (0..parts)
        .map(|part| Generic {
            name: part_name(part),
            conforms: Some(wanted.kind()),
        })
        .collect()
}

/// What a layout's enum gives: its runtime layout, whether it is `Copy` and `Freeze`, its name,
/// and its static identity, when it has one.
struct LayoutMembers {
    rust: Expression,
    copy: Expression,
    freeze: Expression,
    name: Expression,
    identity: Option<TypeIdentity>,
    discriminant: Expression,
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

/// A process-local identity of this composed generic layout kind.
fn composed_type_id() -> Expression {
    let identity = Expression::path("Swift", &["ObjectIdentifier"]).call(vec![
        Expression::Metatype(Type::Named {
            path: vec!["Self".to_owned()],
            arguments: Vec::new(),
        }),
    ]);
    let address = Expression::TypeName(Type::named("Swift", &["UInt"])).call_with(vec![
        labelled("bitPattern", identity),
    ]);
    let low = Expression::TypeName(Type::named("Swift", &["UInt64"])).call(vec![address]);
    Expression::TypeName(Runtime::TypeId.ty(Vec::new())).call_with(vec![
        labelled("low", low),
        labelled(
            "high",
            Expression::Literal(Literal::Integer {
                magnitude: 0,
                negative: false,
            }),
        ),
    ])
}

/// The caseless enum `name` of a layout, generic at `generics` where it is composed.
fn layout_enum(name: String, generics: Vec<Generic>, members: LayoutMembers) -> Declaration {
    let returning = |value: Expression| vec![Statement::Return(Some(value))];
    Declaration::Witness {
        name,
        generics,
        conforms: vec![Runtime::TypeLayoutKind.ty(Vec::new())],
        requirements: Vec::new(),
        members: vec![
            Declaration::StaticComputed {
                name: "rust".to_owned(),
                ty: Runtime::RustLayout.ty(Vec::new()),
                get: returning(members.rust),
            },
            Declaration::StaticComputed {
                name: "layout".to_owned(),
                ty: Runtime::SortLayout.ty(Vec::new()),
                get: returning(Runtime::SortLayout.value().call_with(vec![
                    labelled("size", Expression::Name("rust".to_owned()).member("size")),
                    labelled("copy", members.copy),
                    labelled("freeze", members.freeze),
                ])),
            },
            Declaration::StaticComputed {
                name: "discriminant".to_owned(),
                ty: Runtime::DiscriminantLayout.ty(Vec::new()),
                get: returning(members.discriminant),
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
                body: Some(match members.identity {
                    Some(identity) => returning(type_id_value(identity)),
                    None => returning(composed_type_id()),
                }),
            }),
        ],
    }
}
