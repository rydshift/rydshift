//! Where the parts of what a call lends lie, as the runtime reads them (`IslandLentParts.swift`),
//! for a shared reference the island gives back into one.

use rydshift_ir::body::ElementLayout;
use rydshift_ir::island::lent_layouts::{ElementsKept, LentLayout, LentPart, LentParts};
use rydshift_ir::types::Type;

use crate::runtime::{IslandType, Runtime};
use crate::swift::{Argument, Expression, Literal};

fn number(value: impl Into<u128>) -> Expression {
    Expression::Literal(Literal::Integer {
        magnitude: value.into(),
        negative: false,
    })
}

/// The name a type is told by, which the codec of a reference to one is handed too.
pub(crate) fn kind(ty: &Type) -> Expression {
    Expression::Literal(Literal::String(format!("{ty:?}")))
}

/// `IslandLentRow` of `layout`.
fn row(layout: &ElementLayout) -> Expression {
    let case = |case: &str, row: Expression| {
        Runtime::Island(IslandType::LentRow)
            .value()
            .member(case)
            .call(vec![row])
    };
    match *layout {
        ElementLayout::Row { size, align } => case(
            "row",
            Runtime::ElementRow
                .value()
                .call(vec![number(size), number(align)]),
        ),
        ElementLayout::Entries {
            size,
            align,
            key,
            value,
        } => case(
            "entries",
            Runtime::EntryRow
                .value()
                .call([size, align, key, value].map(number).to_vec()),
        ),
        ElementLayout::Nodes {
            node,
            key,
            value,
            keys,
            values,
        } => case(
            "nodes",
            Runtime::NodeRow.value().call_with(
                [
                    ("node", node),
                    ("key", key),
                    ("value", value),
                    ("keys", keys),
                    ("values", values),
                ]
                .map(|(label, bytes)| Argument {
                    label: Some(label.to_owned()),
                    value: number(bytes),
                })
                .to_vec(),
            ),
        ),
        ElementLayout::Payloads { first, .. } => case("payload", number(first)),
    }
}

/// `IslandLentLayouts` of `layouts`, each type a part is of by its position among them.
pub(super) fn lent_layouts(layouts: &[LentLayout]) -> Expression {
    // One past them all is a type of no part a reference is to.
    let at = |ty: &Type| {
        let position = layouts.iter().position(|layout| layout.ty == *ty);
        number(u128::try_from(position.unwrap_or(layouts.len())).unwrap_or(u128::MAX))
    };
    let parts = |parts: &[LentPart]| {
        Expression::Array(
            parts
                .iter()
                .map(|part| Expression::Tuple(vec![number(part.offset), at(&part.ty)]))
                .collect(),
        )
    };
    let layout = |case: &str| Runtime::Island(IslandType::LentLayout).value().member(case);
    let laid = layouts.iter().map(|laid| match &laid.parts {
        LentParts::Fields(fields) => {
            layout("fields").call(vec![Expression::Array(vec![parts(fields)])])
        }
        LentParts::Variants(variants) => layout("fields").call(vec![Expression::Array(
            variants.iter().map(|(_, fields)| parts(fields)).collect(),
        )]),
        LentParts::Elements {
            element,
            size,
            align,
            kept,
        } => layout("elements").call_with(vec![
            Argument::unlabelled(at(element)),
            Argument::unlabelled(
                Runtime::ElementRow
                    .value()
                    .call(vec![number(*size), number(*align)]),
            ),
            Argument {
                label: Some("apart".to_owned()),
                value: Expression::Literal(Literal::Bool(*kept == ElementsKept::Apart)),
            },
        ]),
        LentParts::Boxed(held) => layout("boxed").call(vec![at(held)]),
        LentParts::Collection { held, layout: laid } => layout("collection").call(vec![
            Expression::Array(held.iter().map(at).collect()),
            row(laid),
        ]),
    });
    Runtime::Island(IslandType::LentLayouts).value().call(vec![
        Expression::Array(layouts.iter().map(|layout| kind(&layout.ty)).collect()),
        Expression::Array(laid.collect()),
    ])
}
