//! The layouts a module hands on as types. Each layout it knows is a caseless enum of its own,
//! and each it composes of what it is handed (`ArgumentLayout::Composed`) a caseless enum generic
//! at the layouts of the atoms it reads, whose members compose theirs (`composer.rs`).

use rydshift_ir::layout::TypeLayout;
use rydshift_ir::layout::recipe::LayoutRecipe;
use rydshift_ir::symbol::SpanId;

use super::composer::{Composer, Read, canonical, flag, labelled, part_name, rust_layout, text};
use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Expression, Function, Generic, Statement, Type};

/// The name of the module's enum of the layout it knows at `index`.
fn known_name(index: usize) -> String {
    format!("_Layout{index}")
}

/// The name of the module's enum of the layout it composes at `index`.
fn composed_name(index: usize) -> String {
    format!("_Composed{index}")
}

/// A layout the module composes: its canonical recipe and the enum that composes it.
pub(crate) struct ComposedLayout {
    recipe: LayoutRecipe,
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
    /// being generated holds them.
    pub(super) fn composed_layout_kind(&self, recipe: &LayoutRecipe, span: SpanId) -> Option<Type> {
        let mut atoms = Vec::new();
        let shape = canonical(recipe, &mut atoms);
        let arguments = atoms
            .iter()
            .map(|atom| self.layout_kind(atom, span))
            .collect::<Option<Vec<_>>>()?;
        let declared = self
            .composed_layouts
            .borrow()
            .iter()
            .position(|composed| composed.recipe == shape);
        let index = match declared {
            Some(index) => index,
            None => {
                let composer = Composer {
                    codegen: self,
                    span,
                };
                let generics = (0..atoms.len())
                    .map(|part| Generic {
                        name: part_name(part),
                        conforms: Some(Runtime::TypeLayoutKind.ty(Vec::new())),
                    })
                    .collect();
                let members = LayoutMembers {
                    rust: composer.read(&shape, Read::Rust)?,
                    copy: composer.read(&shape, Read::Copy)?,
                    freeze: composer.read(&shape, Read::Freeze)?,
                    name: composer.read(&shape, Read::Name)?,
                };
                let mut composed = self.composed_layouts.borrow_mut();
                let index = composed.len();
                composed.push(ComposedLayout {
                    recipe: shape,
                    declaration: layout_enum(composed_name(index), generics, members),
                });
                index
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(composed_name(index));
        Some(Type::Named { path, arguments })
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

/// What a layout's enum gives: its runtime layout, whether it is `Copy` and `Freeze`, and its
/// name.
struct LayoutMembers {
    rust: Expression,
    copy: Expression,
    freeze: Expression,
    name: Expression,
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
        ],
    }
}
