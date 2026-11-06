//! A layout generic code composes of the layouts it is handed (`ArgumentLayout::Composed`): a
//! call of the runtime's `Layouts` for each part of the recipe, as rustc lays out the same parts.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::layout::recipe::{
    Aggregate, AggregateKind, AggregateRepr, IntegerWidth, LayoutFlag, LayoutNiche, LayoutRecipe,
    MemoryLayout, NamePiece,
};
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::SortLayoutField;

/// The largest integer a JavaScript number holds exactly, and every one below it.
const EXACT_NUMBERS: u64 = 1 << 53;

/// A member of the runtime's `Layouts` namespace.
#[derive(Clone, Copy)]
enum Composer {
    Tuple,
    Array,
    Laid,
    Structure,
    Enumeration,
}

impl Composer {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Tuple => "tuple",
            Self::Array => "array",
            Self::Laid => "laid",
            Self::Structure => "structure",
            Self::Enumeration => "enumeration",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A size, an alignment or an offset of a layout, which a number holds exactly where the
    /// type fits in a program's memory as JavaScript counts it.
    pub(super) fn layout_number(&self, value: u64, span: SpanId) -> Option<JsExpression<'a>> {
        if value > EXACT_NUMBERS {
            self.error(
                span,
                "rydshift: a type larger than a JavaScript number counts exactly, whose layout generic code is handed",
            );
            return None;
        }
        Some(self.js.number(value.to_string().parse().ok()?))
    }

    /// The runtime's `RustLayout` fields of `memory`: its size and alignment, then its niche and
    /// that it has no value where it has either.
    pub(super) fn memory_fields(
        &self,
        memory: &MemoryLayout,
        span: SpanId,
    ) -> Option<Vec<(String, JsExpression<'a>)>> {
        let mut fields = vec![
            (
                SortLayoutField::Size.key(),
                self.layout_number(memory.size, span)?,
            ),
            (
                SortLayoutField::Align.key(),
                self.layout_number(memory.align, span)?,
            ),
        ];
        if let Some(niche) = &memory.niche {
            fields.push((SortLayoutField::Niche.key(), self.niche(niche, span)?));
        }
        if memory.uninhabited {
            fields.push((SortLayoutField::Uninhabited.key(), self.js.bool(true)));
        }
        Some(fields)
    }

    fn niche(&self, niche: &LayoutNiche, span: SpanId) -> Option<JsExpression<'a>> {
        Some(self.js.object([
            (
                SortLayoutField::Offset.key(),
                self.layout_number(niche.offset, span)?,
            ),
            (
                SortLayoutField::Bytes.key(),
                self.layout_number(u64::from(niche.bytes), span)?,
            ),
            (
                SortLayoutField::Start.key(),
                self.js.bigint(&niche.start.to_string()),
            ),
            (
                SortLayoutField::End.key(),
                self.js.bigint(&niche.end.to_string()),
            ),
        ]))
    }

    fn repr(&self, repr: &AggregateRepr, span: SpanId) -> Option<JsExpression<'a>> {
        let mut fields = Vec::new();
        if repr.c {
            fields.push((SortLayoutField::C.key(), self.js.bool(true)));
        }
        if let Some(int) = repr.int {
            let bytes: u64 = match int.width {
                IntegerWidth::I8 => 1,
                IntegerWidth::I16 => 2,
                IntegerWidth::I32 => 4,
                IntegerWidth::I64 => 8,
                IntegerWidth::I128 => 16,
            };
            fields.push((
                SortLayoutField::Int.key(),
                self.js.object([
                    (
                        SortLayoutField::Integer.key(),
                        self.layout_number(bytes, span)?,
                    ),
                    (SortLayoutField::Signed.key(), self.js.bool(int.signed)),
                ]),
            ));
        }
        if let Some(pack) = repr.pack {
            fields.push((SortLayoutField::Pack.key(), self.layout_number(pack, span)?));
        }
        if let Some(align) = repr.align {
            fields.push((
                SortLayoutField::Align.key(),
                self.layout_number(align, span)?,
            ));
        }
        Some(self.js.object(fields))
    }

    fn compose(&self, composer: Composer, arguments: Vec<JsExpression<'a>>) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Layouts, composer.as_str()),
            arguments,
        )
    }

    /// The layout `recipe` composes, of what the code it is composed in holds.
    pub(super) fn composed_layout(
        &self,
        recipe: &LayoutRecipe,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        Some(match recipe {
            LayoutRecipe::Part(layout) => self.layout_value(layout, span)?,
            LayoutRecipe::Laid {
                memory,
                copy,
                freeze,
                name,
            } => self.compose(
                Composer::Laid,
                vec![
                    self.js.object(self.memory_fields(memory, span)?),
                    self.flag(copy, span)?,
                    self.flag(freeze, span)?,
                    self.name(name, span)?,
                ],
            ),
            LayoutRecipe::Tuple(parts) => {
                self.compose(Composer::Tuple, vec![self.parts(parts, span)?])
            }
            LayoutRecipe::Array { element, count } => self.compose(
                Composer::Array,
                vec![
                    self.composed_layout(element, span)?,
                    self.layout_number(*count, span)?,
                ],
            ),
            LayoutRecipe::Aggregate(aggregate) => self.aggregate(aggregate, span)?,
        })
    }

    fn parts(&self, parts: &[LayoutRecipe], span: SpanId) -> Option<JsExpression<'a>> {
        let parts = parts
            .iter()
            .map(|part| self.composed_layout(part, span))
            .collect::<Option<Vec<_>>>()?;
        Some(self.js.array(parts))
    }

    fn flag(&self, flag: &LayoutFlag, span: SpanId) -> Option<JsExpression<'a>> {
        Some(match flag {
            LayoutFlag::Always => self.js.bool(true),
            LayoutFlag::Never => self.js.bool(false),
            LayoutFlag::WhereEach(parts) => self.parts(parts, span)?,
        })
    }

    fn name(&self, pieces: &[NamePiece], span: SpanId) -> Option<JsExpression<'a>> {
        let pieces = pieces
            .iter()
            .map(|piece| match piece {
                NamePiece::Text(text) => Some(self.js.string(text)),
                NamePiece::Part(part) => self.composed_layout(part, span),
            })
            .collect::<Option<Vec<_>>>()?;
        Some(self.js.array(pieces))
    }

    fn aggregate(&self, aggregate: &Aggregate, span: SpanId) -> Option<JsExpression<'a>> {
        let traits = self.js.object([
            (
                SortLayoutField::Repr.key(),
                self.repr(&aggregate.repr, span)?,
            ),
            (
                SortLayoutField::HidesNiche.key(),
                self.js.bool(aggregate.hides_niche),
            ),
            (
                SortLayoutField::Copy.key(),
                self.flag(&aggregate.copy, span)?,
            ),
            (
                SortLayoutField::Freeze.key(),
                self.flag(&aggregate.freeze, span)?,
            ),
            (
                SortLayoutField::Name.key(),
                self.name(&aggregate.name, span)?,
            ),
        ]);
        Some(match aggregate.kind {
            AggregateKind::Struct { maybe_unsized } => {
                let fields = aggregate.variants.first().map_or(&[][..], Vec::as_slice);
                self.compose(
                    Composer::Structure,
                    vec![
                        self.parts(fields, span)?,
                        self.js.bool(maybe_unsized),
                        traits,
                    ],
                )
            }
            AggregateKind::Enum => {
                let variants = aggregate
                    .variants
                    .iter()
                    .map(|fields| self.parts(fields, span))
                    .collect::<Option<Vec<_>>>()?;
                let discriminants = aggregate
                    .discriminants
                    .iter()
                    .map(|value| self.js.bigint(&value.to_string()));
                self.compose(
                    Composer::Enumeration,
                    vec![
                        self.js.array(variants),
                        self.js.array(discriminants),
                        traits,
                    ],
                )
            }
        })
    }
}
