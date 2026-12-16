//! A layout looked up in the program's table (`ArgumentLayout::Tabled`): a caseless enum generic
//! at the layouts of the atoms that key it, whose members read the entry of their identities.

use rydshift_ir::call::TypeIdentity;
use rydshift_ir::layout::ComposedIdentity;
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::Wanted;
use super::composer::part_name;
use super::kinds::{IdentityMember, LayoutMembers, layout_enum, part_generics};
use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{Declaration, Expression, Literal, Type};
use crate::witnesses::names::type_id_value;

/// The name of the module's enum of the layout it looks up at `index`.
fn tabled_name(index: usize) -> String {
    format!("_Tabled{index}")
}

impl SwiftCodegen<'_> {
    /// The module's enum that looks up `key` in the table, at the layouts of the atoms that key
    /// it as the code being generated holds them.
    pub(super) fn tabled_layout_kind(&self, key: &ComposedIdentity, span: SpanId) -> Option<Type> {
        let arguments = key
            .atoms
            .iter()
            .map(|atom| self.layout_kind(atom, span))
            .collect::<Option<Vec<_>>>()?;
        let shape = (key.template, arguments.len());
        let index = {
            let mut tabled = self.tabled_layouts.borrow_mut();
            match tabled.iter().position(|known| *known == shape) {
                Some(index) => index,
                None => {
                    tabled.push(shape);
                    tabled.len().saturating_sub(1)
                }
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(tabled_name(index));
        Some(Type::Named { path, arguments })
    }

    /// The layout of the own type parameter at `position` of `member`, which the call it runs
    /// under hands it (`LayoutFrames`): an enum of the module's that reads it from the frame.
    pub(super) fn framed_layout_kind(&self, member: SymbolId, position: usize) -> Type {
        let shape = (member, position);
        let index = {
            let mut framed = self.framed_layouts.borrow_mut();
            match framed.iter().position(|known| *known == shape) {
                Some(index) => index,
                None => {
                    framed.push(shape);
                    framed.len().saturating_sub(1)
                }
            }
        };
        let mut path = paths::namespace(self.module);
        path.push(format!("FramedLayout{index}"));
        Type::Named {
            path,
            arguments: Vec::new(),
        }
    }

    /// The enums of the layouts this module reads from the frames of the calls it runs under.
    pub(super) fn framed_declarations(&self) -> Vec<Declaration> {
        self.framed_layouts
            .take()
            .into_iter()
            .enumerate()
            .map(|(index, (member, position))| {
                let entry = || {
                    Expression::TypeName(Runtime::Layout(LayoutName::LayoutFrames).ty(Vec::new()))
                        .member("framed")
                        .call(vec![
                            Expression::Literal(Literal::String(rydshift_ir::layout::frame_key(
                                member,
                            ))),
                            Expression::Typed {
                                literal: Literal::Integer {
                                    magnitude: u128::try_from(position).unwrap_or(u128::MAX),
                                    negative: false,
                                },
                                ty: Type::named("Swift", &["Int"]),
                            },
                        ])
                };
                layout_enum(
                    format!("FramedLayout{index}"),
                    Vec::new(),
                    LayoutMembers {
                        rust: entry().member("rust"),
                        copy: entry().member("copy"),
                        freeze: entry().member("freeze"),
                        drop_free: entry().member("dropFree"),
                        name: entry().member("name"),
                        identity: IdentityMember::Read(entry().member("id")),
                        discriminant: entry().member("discriminant"),
                    },
                )
            })
            .collect()
    }

    /// The enums of the layouts this module looks up in the table.
    pub(super) fn tabled_declarations(&self) -> Vec<Declaration> {
        self.tabled_layouts
            .take()
            .into_iter()
            .enumerate()
            .map(|(index, (template, parts))| {
                let entry = || tabled_entry(template, parts);
                layout_enum(
                    tabled_name(index),
                    part_generics(parts, Wanted::Always),
                    LayoutMembers {
                        rust: entry().member("rust"),
                        copy: entry().member("copy"),
                        freeze: entry().member("freeze"),
                        drop_free: entry().member("dropFree"),
                        name: entry().member("name"),
                        identity: IdentityMember::Read(entry().member("id")),
                        discriminant: entry().member("discriminant"),
                    },
                )
            })
            .collect()
    }
}

/// The table's entry of `template` and the identities of the enum's `parts` atoms.
fn tabled_entry(template: TypeIdentity, parts: usize) -> Expression {
    let atoms = (0..parts)
        .map(|part| {
            Expression::TypeName(Type::Named {
                path: vec![part_name(part)],
                arguments: Vec::new(),
            })
            .member("id")
            .call(Vec::new())
        })
        .collect();
    Expression::TypeName(Runtime::Layout(LayoutName::TabledLayouts).ty(Vec::new()))
        .member("entry")
        .call(vec![type_id_value(template), Expression::Array(atoms)])
}
