//! How a composed layout's enum composes its parts': a recipe made canonical, each layout it
//! holds whole one of the enum's parts, and what each of its members reads of it, as the
//! runtime's `slice/sort/layout/` composes a layout of its parts'.

use std::cell::RefCell;
use std::collections::BTreeSet;

use rydshift_ir::layout::ArgumentLayout;
use rydshift_ir::layout::recipe::{
    Aggregate, AggregateKind, AggregateRepr, IntegerWidth, LayoutFlag, LayoutNiche, LayoutRecipe,
    MemoryLayout, NamePiece,
};
use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{Argument, Expression, Literal, Type};

/// The type parameter of the layout of the atom at `index` a composed layout reads.
pub(super) fn part_name(index: usize) -> String {
    format!("Part{index}")
}

/// The value the same is bound to where it may be missing.
pub(super) fn bound_name(index: usize) -> String {
    format!("part{index}")
}

fn number(value: u128, ty: &str) -> Expression {
    Expression::Typed {
        literal: Literal::Integer {
            magnitude: value,
            negative: false,
        },
        ty: Type::named("Swift", &[ty]),
    }
}

fn integer(value: u64) -> Expression {
    number(u128::from(value), "Int")
}

pub(super) fn flag(value: bool) -> Expression {
    Expression::Literal(Literal::Bool(value))
}

pub(super) fn text(value: &str) -> Expression {
    Runtime::Str
        .value()
        .call(vec![Expression::Literal(Literal::String(value.to_owned()))])
}

pub(super) fn labelled(label: &str, value: Expression) -> Argument {
    Argument {
        label: Some(label.to_owned()),
        value,
    }
}

/// `left && right` over `flags`: true of none.
fn all(flags: Vec<Expression>) -> Expression {
    flags
        .into_iter()
        .reduce(|left, right| Expression::Binary {
            operator: "&&",
            lhs: Box::new(left),
            rhs: Box::new(right),
        })
        .unwrap_or(flag(true))
}

/// The runtime's `LayoutNiche` of `niche`.
fn niche(niche: &LayoutNiche) -> Expression {
    Runtime::Layout(LayoutName::LayoutNiche)
        .value()
        .call_with(vec![
            labelled("offset", integer(niche.offset)),
            labelled("bytes", integer(u64::from(niche.bytes))),
            labelled("start", number(niche.start, "UInt128")),
            labelled("end", number(niche.end, "UInt128")),
        ])
}

/// The runtime's `RustLayout` of `memory`.
pub(super) fn rust_layout(memory: &MemoryLayout) -> Expression {
    let mut arguments = vec![
        labelled("size", integer(memory.size)),
        labelled("align", integer(memory.align)),
    ];
    if let Some(held) = &memory.niche {
        arguments.push(labelled("niche", niche(held)));
    }
    if memory.uninhabited {
        arguments.push(labelled("uninhabited", flag(true)));
    }
    Runtime::Layout(LayoutName::RustLayout)
        .value()
        .call_with(arguments)
}

/// The runtime's `LayoutRepr` of `repr`: `.rust` for `repr(Rust)`.
fn repr(repr: &AggregateRepr) -> Expression {
    let mut arguments = Vec::new();
    if repr.repr_c {
        arguments.push(labelled("cRepr", flag(true)));
    }
    if let Some(int) = repr.int {
        let width = match int.width {
            IntegerWidth::I8 => "i8",
            IntegerWidth::I16 => "i16",
            IntegerWidth::I32 => "i32",
            IntegerWidth::I64 => "i64",
            IntegerWidth::I128 => "i128",
        };
        arguments.push(labelled(
            "int",
            Expression::Tuple(vec![
                Runtime::Layout(LayoutName::LayoutInteger)
                    .value()
                    .member(width),
                flag(int.signed),
            ]),
        ));
    }
    if let Some(pack) = repr.pack {
        arguments.push(labelled("pack", integer(pack)));
    }
    if let Some(align) = repr.align {
        arguments.push(labelled("align", integer(align)));
    }
    if arguments.is_empty() {
        return Runtime::Layout(LayoutName::LayoutRepr)
            .value()
            .member("rust");
    }
    Runtime::Layout(LayoutName::LayoutRepr)
        .value()
        .call_with(arguments)
}

/// `recipe` with each layout it holds whole replaced by its position among `atoms`, met in
/// order, and what it composes of other recipes composed in place.
pub(super) fn canonical(recipe: &LayoutRecipe, atoms: &mut Vec<ArgumentLayout>) -> LayoutRecipe {
    let flagged = |value: &LayoutFlag, atoms: &mut Vec<ArgumentLayout>| match value {
        LayoutFlag::Always => LayoutFlag::Always,
        LayoutFlag::Never => LayoutFlag::Never,
        LayoutFlag::WhereEach(parts) => {
            LayoutFlag::WhereEach(parts.iter().map(|part| canonical(part, atoms)).collect())
        }
    };
    let named = |pieces: &[NamePiece], atoms: &mut Vec<ArgumentLayout>| -> Vec<NamePiece> {
        pieces
            .iter()
            .map(|piece| match piece {
                NamePiece::Text(written) => NamePiece::Text(written.clone()),
                NamePiece::Part(part) => NamePiece::Part(Box::new(canonical(part, atoms))),
            })
            .collect()
    };
    match recipe {
        LayoutRecipe::Part(ArgumentLayout::Composed(inner)) => canonical(&inner.recipe, atoms),
        LayoutRecipe::Part(
            layout @ (ArgumentLayout::Known(_)
            | ArgumentLayout::Need(_)
            | ArgumentLayout::Requirement(_)
            | ArgumentLayout::Tabled(_)
            | ArgumentLayout::Framed { .. }
            | ArgumentLayout::Unknown
            | ArgumentLayout::Unread),
        ) => LayoutRecipe::Part(ArgumentLayout::Need(atom_position(layout, atoms))),
        LayoutRecipe::Laid {
            memory,
            copy,
            freeze,
            drop_free,
            name,
        } => LayoutRecipe::Laid {
            memory: memory.clone(),
            copy: flagged(copy, atoms),
            freeze: flagged(freeze, atoms),
            drop_free: flagged(drop_free, atoms),
            name: named(name, atoms),
        },
        LayoutRecipe::Tuple(parts) => {
            LayoutRecipe::Tuple(parts.iter().map(|part| canonical(part, atoms)).collect())
        }
        LayoutRecipe::Array { element, count } => LayoutRecipe::Array {
            element: Box::new(canonical(element, atoms)),
            count: *count,
        },
        LayoutRecipe::Aggregate(aggregate) => LayoutRecipe::Aggregate(Box::new(Aggregate {
            kind: aggregate.kind,
            variants: aggregate
                .variants
                .iter()
                .map(|fields| fields.iter().map(|field| canonical(field, atoms)).collect())
                .collect(),
            discriminants: aggregate.discriminants.clone(),
            repr: aggregate.repr,
            hides_niche: aggregate.hides_niche,
            copy: flagged(&aggregate.copy, atoms),
            freeze: flagged(&aggregate.freeze, atoms),
            drop_free: flagged(&aggregate.drop_free, atoms),
            name: named(&aggregate.name, atoms),
        })),
    }
}

/// The position of `layout` among `atoms`, where it is added when it is not one yet.
pub(super) fn atom_position(layout: &ArgumentLayout, atoms: &mut Vec<ArgumentLayout>) -> usize {
    atoms
        .iter()
        .position(|atom| atom == layout)
        .unwrap_or_else(|| {
            atoms.push(layout.clone());
            atoms.len().saturating_sub(1)
        })
}

/// What of a composed layout an expression reads.
#[derive(Clone, Copy)]
pub(super) enum Read {
    Rust,
    Copy,
    Freeze,
    DropFree,
    Name,
}

/// Where a composed layout reads its parts' layouts.
#[derive(Clone, Copy)]
pub(super) enum Parts {
    /// Each part's type parameter, all of whose layout is there.
    Kinds,
    /// The runtime layout each part's may-be-missing layout is bound to, which is all that is read
    /// of it.
    Bound,
}

/// What reads a composed layout's parts, at the span that composes it.
pub(super) struct Composer<'codegen, 'ir> {
    pub(super) codegen: &'codegen SwiftCodegen<'ir>,
    pub(super) span: SpanId,
    pub(super) parts: Parts,
    /// The parts read bound, which the enum binds by name: a part whose layout a type lays out
    /// whatever it is, as a box's, is not read.
    pub(super) read_bound: RefCell<BTreeSet<usize>>,
}

impl Composer<'_, '_> {
    /// What `read` reads of `recipe`, a canonical recipe whose atoms are its enum's parts.
    pub(super) fn read(&self, recipe: &LayoutRecipe, read: Read) -> Option<Expression> {
        let flagged = |value: &LayoutFlag| match value {
            LayoutFlag::Always => Some(flag(true)),
            LayoutFlag::Never => Some(flag(false)),
            LayoutFlag::WhereEach(parts) => self.each(parts, read).map(all),
        };
        Some(match recipe {
            LayoutRecipe::Part(ArgumentLayout::Need(part)) => {
                let kind = Expression::TypeName(Type::Named {
                    path: vec![part_name(*part)],
                    arguments: Vec::new(),
                });
                match (self.parts, read) {
                    (Parts::Kinds, Read::Rust) => kind.member("rust"),
                    (Parts::Kinds, Read::Copy) => kind.member("layout").member("copy"),
                    (Parts::Kinds, Read::Freeze) => kind.member("layout").member("freeze"),
                    (Parts::Kinds, Read::DropFree) => kind.member("dropFree"),
                    (Parts::Kinds, Read::Name) => kind.member("name").call(Vec::new()),
                    (Parts::Bound, Read::Rust) => {
                        self.read_bound.borrow_mut().insert(*part);
                        Expression::Name(bound_name(*part))
                    }
                    (Parts::Bound, Read::Copy | Read::Freeze | Read::DropFree | Read::Name) => {
                        self.codegen.error(
                            self.span,
                            "rydshift: a composed layout that may be missing read for more than its size",
                        );
                        return None;
                    }
                }
            }
            LayoutRecipe::Part(
                ArgumentLayout::Known(_)
                | ArgumentLayout::Requirement(_)
                | ArgumentLayout::Composed(_)
                | ArgumentLayout::Tabled(_)
                | ArgumentLayout::Framed { .. }
                | ArgumentLayout::Unknown
                | ArgumentLayout::Unread,
            ) => {
                self.codegen.error(
                    self.span,
                    "rydshift: a composed layout that reads what is none of its parts",
                );
                return None;
            }
            LayoutRecipe::Laid {
                memory,
                copy,
                freeze,
                drop_free,
                name,
            } => match read {
                Read::Rust => rust_layout(memory),
                Read::Copy => flagged(copy)?,
                Read::Freeze => flagged(freeze)?,
                Read::DropFree => flagged(drop_free)?,
                Read::Name => self.named(name)?,
            },
            LayoutRecipe::Tuple(parts) => match read {
                Read::Rust => Runtime::Layout(LayoutName::RustLayout)
                    .value()
                    .member("univariant")
                    .call_with(vec![
                        Argument::unlabelled(Expression::Array(self.each(parts, read)?)),
                        Argument::unlabelled(
                            Runtime::Layout(LayoutName::LayoutRepr)
                                .value()
                                .member("rust"),
                        ),
                        labelled("maybeUnsized", flag(!parts.is_empty())),
                    ]),
                Read::Copy | Read::Freeze | Read::DropFree => all(self.each(parts, read)?),
                Read::Name => {
                    let mut pieces = vec![NamePiece::Text("(".to_owned())];
                    for (position, part) in parts.iter().enumerate() {
                        if position > 0 {
                            pieces.push(NamePiece::Text(", ".to_owned()));
                        }
                        pieces.push(NamePiece::Part(Box::new(part.clone())));
                    }
                    let close = if parts.len() == 1 { ",)" } else { ")" };
                    pieces.push(NamePiece::Text(close.to_owned()));
                    self.named(&pieces)?
                }
            },
            LayoutRecipe::Array { element, count } => match read {
                Read::Rust => Runtime::Layout(LayoutName::RustLayout)
                    .value()
                    .member("array")
                    .call(vec![self.read(element, read)?, integer(*count)]),
                // `[T; N]` is `Copy` and `Freeze` where `T` is, whatever `N`, and an empty one
                // has no drop glue.
                Read::Copy | Read::Freeze => self.read(element, read)?,
                Read::DropFree if *count == 0 => flag(true),
                Read::DropFree => self.read(element, read)?,
                Read::Name => self.named(&[
                    NamePiece::Text("[".to_owned()),
                    NamePiece::Part(element.clone()),
                    NamePiece::Text(format!("; {count}]")),
                ])?,
            },
            LayoutRecipe::Aggregate(aggregate) => match read {
                Read::Rust => self.aggregate(aggregate)?,
                Read::Copy => flagged(&aggregate.copy)?,
                Read::Freeze => flagged(&aggregate.freeze)?,
                Read::DropFree => flagged(&aggregate.drop_free)?,
                Read::Name => self.named(&aggregate.name)?,
            },
        })
    }

    fn each(&self, parts: &[LayoutRecipe], read: Read) -> Option<Vec<Expression>> {
        parts.iter().map(|part| self.read(part, read)).collect()
    }

    /// A name of its pieces, each part's name where it reads one.
    fn named(&self, pieces: &[NamePiece]) -> Option<Expression> {
        let pieces = pieces
            .iter()
            .map(|piece| match piece {
                NamePiece::Text(written) => Some(text(written)),
                NamePiece::Part(part) => self.read(part, Read::Name),
            })
            .collect::<Option<Vec<_>>>()?;
        Some(
            Runtime::SortLayout
                .value()
                .member("joinedName")
                .call(vec![Expression::Array(pieces)]),
        )
    }

    /// The runtime's layout of `aggregate`, of its fields' layouts.
    fn aggregate(&self, aggregate: &Aggregate) -> Option<Expression> {
        let laid = match aggregate.kind {
            AggregateKind::Struct { maybe_unsized } => {
                let fields = aggregate.variants.first().map_or(&[][..], Vec::as_slice);
                Runtime::Layout(LayoutName::RustLayout)
                    .value()
                    .member("univariant")
                    .call_with(vec![
                        Argument::unlabelled(Expression::Array(self.each(fields, Read::Rust)?)),
                        Argument::unlabelled(repr(&aggregate.repr)),
                        labelled("maybeUnsized", flag(maybe_unsized)),
                    ])
            }
            AggregateKind::Enum => {
                let variants = aggregate
                    .variants
                    .iter()
                    .map(|fields| self.each(fields, Read::Rust).map(Expression::Array))
                    .collect::<Option<Vec<_>>>()?;
                let discriminants = aggregate
                    .discriminants
                    .iter()
                    .map(|value| number(*value, "UInt128"))
                    .collect();
                Runtime::Layout(LayoutName::RustLayout)
                    .value()
                    .member("enumeration")
                    .call_with(vec![
                        Argument::unlabelled(Expression::Array(variants)),
                        labelled("discriminants", Expression::Array(discriminants)),
                        Argument::unlabelled(repr(&aggregate.repr)),
                    ])
            }
        };
        Some(if aggregate.hides_niche {
            laid.member("withoutNiche")
        } else {
            laid
        })
    }
}

#[cfg(test)]
mod tests {
    use rydshift_ir::layout::recipe::{AggregateRepr, IntegerWidth, ReprInteger};

    use super::repr;
    use crate::swift::Expression;

    /// The source of the runtime's `LayoutRepr` initializer, whose labels `repr` writes.
    fn layout_repr_initializer() -> String {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../mirror/swift/Sources/RydshiftMirror/slice/sort/layout/RustLayout.swift");
        let source = std::fs::read_to_string(&path).unwrap_or_default();
        let declared = source
            .split_once("public struct LayoutRepr")
            .map_or("", |(_, rest)| rest);
        declared
            .split_once("public init(")
            .and_then(|(_, rest)| rest.split_once(") {"))
            .map_or_else(String::new, |(parameters, _)| parameters.to_owned())
    }

    #[test]
    fn each_label_a_repr_is_written_with_is_the_runtimes() {
        let written = repr(&AggregateRepr {
            repr_c: true,
            int: Some(ReprInteger {
                width: IntegerWidth::I8,
                signed: false,
            }),
            pack: Some(1),
            align: Some(8),
        });
        let Expression::Call { arguments, .. } = written else {
            panic!("a repr of every part is written as a call of the initializer");
        };
        let initializer = layout_repr_initializer();
        assert!(
            !initializer.is_empty(),
            "the runtime declares `LayoutRepr.init`"
        );
        let labels: Vec<String> = arguments
            .into_iter()
            .filter_map(|argument| argument.label)
            .collect();
        assert_eq!(labels.len(), 4);
        for label in labels {
            assert!(
                initializer.contains(&format!("{label}:")),
                "`LayoutRepr.init` takes no `{label}:`"
            );
        }
    }
}
