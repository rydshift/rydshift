//! How what a collection holds lies, as a type a witness is handed (`ops/PlacedIndex.swift`): the
//! module's own enum of what rustc measures, declared once, or the runtime's of the layouts generic
//! code is handed.

use rydshift_ir::body::{ElementLayout, HandedBytes, HandedLayout, LaidElements};
use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::paths;
use crate::runtime::{PlacedName, Runtime};
use crate::swift::{Argument, Declaration, Expression, Literal, Statement, Type};

/// Where the runtime reads the keys and the values of a B-tree's `LeafNode`.
const LEAF_KEYS: HandedBytes = HandedBytes::Field {
    layout: 0,
    variant: 0,
    field: 3,
};
const LEAF_VALUES: HandedBytes = HandedBytes::Field {
    layout: 0,
    variant: 0,
    field: 4,
};

/// Where it reads the value a lazy cell makes, in its state, and what a `Cow` owns; and the value a
/// lazy lock makes, in itself.
const SECOND_VARIANT: HandedBytes = HandedBytes::Field {
    layout: 0,
    variant: 1,
    field: 0,
};
const SECOND_FIELD: HandedBytes = HandedBytes::Field {
    layout: 0,
    variant: 0,
    field: 1,
};

/// The name of the module's enum of the row it knows at `index`.
fn row_name(index: usize) -> String {
    format!("_Row{index}")
}

/// The runtime's row of `layout`, and its type: of a payload, how far into its holder it lies.
fn row_value(layout: ElementLayout<Expression>) -> (Type, Expression) {
    let (row, values) = match layout {
        ElementLayout::Row { size, align } => (
            Runtime::ElementRow,
            vec![Argument::unlabelled(size), Argument::unlabelled(align)],
        ),
        ElementLayout::Entries {
            size,
            align,
            key,
            value,
        } => (
            Runtime::EntryRow,
            [size, align, key, value]
                .into_iter()
                .map(Argument::unlabelled)
                .collect(),
        ),
        ElementLayout::Nodes {
            node,
            key,
            value,
            keys,
            values,
        } => (
            Runtime::NodeRow,
            [
                ("node", node),
                ("key", key),
                ("value", value),
                ("keys", keys),
                ("values", values),
            ]
            .into_iter()
            .map(|(label, value)| Argument {
                label: Some(label.to_owned()),
                value,
            })
            .collect(),
        ),
        ElementLayout::Payloads { first, .. } => {
            return (Type::named("Swift", &["UInt"]), first);
        }
    };
    (row.ty(Vec::new()), row.value().call_with(values))
}

impl SwiftCodegen<'_> {
    /// How `elements` lie, as a type.
    pub(crate) fn laid_kind(&self, elements: &LaidElements, span: SpanId) -> Option<Type> {
        match elements {
            LaidElements::Known(layout) => Some(self.known_row(*layout)),
            LaidElements::Handed(handed) => self.handed_row(handed, span),
        }
    }

    /// The module's enum of the row `layout`, which it declares once.
    fn known_row(&self, layout: ElementLayout) -> Type {
        let mut rows = self.known_rows.borrow_mut();
        let index = rows
            .iter()
            .position(|known| *known == layout)
            .unwrap_or_else(|| {
                rows.push(layout);
                rows.len().saturating_sub(1)
            });
        let mut path = paths::namespace(self.module);
        path.push(row_name(index));
        Type::Named {
            path,
            arguments: Vec::new(),
        }
    }

    /// The runtime's row of the layouts `handed`'s site hands.
    fn handed_row(&self, handed: &HandedLayout, span: SpanId) -> Option<Type> {
        let name = match handed.elements {
            ElementLayout::Row { .. } => PlacedName::LaidElement,
            ElementLayout::Entries { .. } => PlacedName::LaidEntry,
            ElementLayout::Nodes { keys, values, .. }
                if keys == LEAF_KEYS && values == LEAF_VALUES =>
            {
                PlacedName::LaidNode
            }
            ElementLayout::Payloads { first, .. } if first == SECOND_VARIANT => {
                PlacedName::LaidSecondVariant
            }
            ElementLayout::Payloads { first, .. } if first == SECOND_FIELD => {
                PlacedName::LaidSecondField
            }
            ElementLayout::Nodes { .. } | ElementLayout::Payloads { .. } => {
                self.error(
                    span,
                    "rydshift: a map, a `Cow` or a lazy cell whose parts lie otherwise than the runtime reads them",
                );
                return None;
            }
        };
        let kinds = self
            .site_layouts(handed.site, span)?
            .iter()
            .map(|layout| self.layout_kind(layout, span))
            .collect::<Option<Vec<_>>>()?;
        Some(Runtime::Placed(name).ty(kinds))
    }

    /// The enums of the rows this module knows.
    pub(crate) fn row_declarations(&self) -> Vec<Declaration> {
        let unsigned = |bytes| {
            Some(Expression::Typed {
                literal: Literal::Integer {
                    magnitude: u128::from(bytes),
                    negative: false,
                },
                ty: Type::named("Swift", &["UInt"]),
            })
        };
        self.known_rows
            .take()
            .into_iter()
            .enumerate()
            .filter_map(|(index, layout)| {
                let (ty, value) = row_value(layout.measured(unsigned)?);
                Some(Declaration::Witness {
                    name: row_name(index),
                    generics: Vec::new(),
                    conforms: vec![Runtime::Placed(PlacedName::LaidKind).ty(Vec::new())],
                    requirements: Vec::new(),
                    members: vec![Declaration::StaticComputed {
                        name: "row".to_owned(),
                        ty,
                        get: vec![Statement::Return(Some(value))],
                        set: None,
                    }],
                })
            })
            .collect()
    }
}
