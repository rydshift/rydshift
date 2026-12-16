//! A layout generic code composes of the layouts it is handed (`ArgumentLayout::Composed`): a
//! call of the runtime's `Layouts` for each part of the recipe, as rustc lays out the same parts.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::layout::recipe::{
    Aggregate, AggregateKind, AggregateRepr, IntegerWidth, LayoutFlag, LayoutNiche, LayoutRecipe,
    MemoryLayout, NamePiece,
};
use rydshift_ir::layout::{ComposedIdentity, ComposedLayout, IdentityEntry};
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::vec::SortLayoutField;

/// The largest integer a JavaScript number holds exactly, and every one below it.
const EXACT_NUMBERS: u64 = 1 << 53;

/// A member of the runtime's `Layouts` namespace that composes a layout or reads one.
#[derive(Clone, Copy)]
enum Composer {
    Tuple,
    Array,
    Laid,
    Structure,
    Enumeration,
    Identified,
    IdentityOf,
    Tabled,
    SetTabled,
    Unread,
}

impl Composer {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Tuple => "tuple",
            Self::Array => "array",
            Self::Laid => "laid",
            Self::Structure => "structure",
            Self::Enumeration => "enumeration",
            Self::Identified => "identified",
            Self::IdentityOf => "identityOf",
            Self::Tabled => "tabled",
            Self::SetTabled => "setTabled",
            Self::Unread => "unread",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A size, an alignment or an offset of a layout, which a number holds exactly where the
    /// type fits in a program's memory as JavaScript counts it.
    pub(super) fn layout_number(&self, value: u64, _span: SpanId) -> Option<JsExpression<'a>> {
        if value > EXACT_NUMBERS {
            return Some(self.js.bigint(&value.to_string()));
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
        if repr.repr_c {
            fields.push((SortLayoutField::ReprC.key(), self.js.bool(true)));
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

    /// `Layouts.unread`: what is handed for a type that does not exist at the site, whose
    /// fields nothing reads.
    /// The layout a frame hands for a type parameter no type of the calling code gives.
    pub(crate) fn unframed_layout(&self) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Layouts, "unframed")
    }

    pub(super) fn unread_layout(&self) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Layouts, Composer::Unread.as_str())
    }

    /// The identity of the type of `layout`, a layout generic code is handed whole.
    pub(crate) fn layout_identity(&self, layout: JsExpression<'a>) -> JsExpression<'a> {
        self.compose(Composer::IdentityOf, vec![layout])
    }

    /// The layout `key` looks up in the program's table, of what the code it is looked up in
    /// holds of the atoms that key it.
    pub(super) fn tabled_layout(
        &self,
        key: &ComposedIdentity,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let atoms = key
            .atoms
            .iter()
            .map(|atom| self.layout_value(atom, span))
            .collect::<Option<Vec<_>>>()?;
        Some(self.compose(
            Composer::Tabled,
            vec![
                self.js.string(&key.template.to_string()),
                self.js.array(atoms),
            ],
        ))
    }

    /// `Layouts.setTabled([[template, atoms, layout], ..])`: the program's table of the layout
    /// of each instance generic code is handed from it, of `entries`.
    pub(crate) fn set_tabled_layouts(
        &self,
        entries: &[IdentityEntry],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let mut rows = Vec::new();
        for entry in entries {
            let Some(layout) = &entry.layout else {
                continue;
            };
            rows.push(js.array([
                js.string(&entry.template.to_string()),
                js.array(entry.atoms.iter().map(|atom| js.string(&atom.to_string()))),
                self.known_layout(layout, span)?,
            ]));
        }
        Some(self.compose(Composer::SetTabled, vec![js.array(rows)]))
    }

    /// The layout `composed` composes, of what the code it is composed in holds, its identity
    /// the program's table's where generic code reads it.
    pub(super) fn identified_layout(
        &self,
        composed: &ComposedLayout,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let layout = self.composed_layout(&composed.recipe, span)?;
        let Some(identity) = &composed.identity else {
            return Some(layout);
        };
        let atoms = identity
            .atoms
            .iter()
            .map(|atom| self.layout_value(atom, span))
            .collect::<Option<Vec<_>>>()?;
        Some(self.compose(
            Composer::Identified,
            vec![
                layout,
                self.js.string(&identity.template.to_string()),
                self.js.array(atoms),
            ],
        ))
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
                drop_free,
                name,
            } => self.compose(
                Composer::Laid,
                vec![
                    self.js.object(self.memory_fields(memory, span)?),
                    self.flag(copy, span)?,
                    self.flag(freeze, span)?,
                    self.flag(drop_free, span)?,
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
                SortLayoutField::DropFree.key(),
                self.flag(&aggregate.drop_free, span)?,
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
