//! The layouts generic code is handed (`rydshift_ir::layout`): a function or the record of an impl
//! takes one parameter for each layout it needs, the member of a record that meets a trait's
//! method one for each the method's calls hand, which the record hands on to the function
//! (`required.rs`), and a site hands on what the resolver settled, composing a type built of
//! what the code is handed as rustc lays it out (`composed.rs`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Literal;
use rydshift_ir::layout::{ArgumentLayout, LayoutSite, TypeLayout};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::TsCodegen;
use super::js::Param as JsParam;
use super::names::Positional;
use super::runtime::RuntimeValue;
use super::runtime::methods::DiscriminantMember;
use super::runtime::types::RuntimeType;
use super::runtime::vec::SortLayoutField;

mod composed;
mod measure;
mod required;

impl<'a> TsCodegen<'_, 'a> {
    /// The parameter `name` of a layout: one a hash map's or a vector's growth alone reads may
    /// be missing.
    fn layout_param(&self, name: String, hard: bool) -> JsParam<'a> {
        let layout = self.runtime_type(RuntimeType::SortLayout);
        JsParam {
            name,
            ty: Some(if hard {
                layout
            } else {
                self.js.ty_union(vec![layout, self.js.ty_undefined()])
            }),
            optional: false,
        }
    }

    /// The layouts the function or the impl `symbol` needs: whether each must be handed.
    pub(crate) fn needed_layouts(&self, symbol: SymbolId) -> &[bool] {
        self.krate
            .layouts_of(symbol.krate)
            .map_or(&[][..], |layouts| layouts.needs(symbol))
    }

    /// The layout parameters of the function or the record of the impl `symbol`.
    pub(crate) fn bind_layouts(&self, symbol: SymbolId) -> Vec<JsParam<'a>> {
        self.needed_layouts(symbol)
            .iter()
            .enumerate()
            .map(|(index, hard)| self.layout_param(Positional::Layout.name(index), *hard))
            .collect()
    }

    /// What a site hands on.
    pub(crate) fn site_layouts(
        &self,
        site: Option<LayoutSite>,
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let Some(site) = site else {
            return Vec::new();
        };
        let Some(handed) = self
            .krate
            .layouts_of(site.krate)
            .and_then(|layouts| layouts.site(site.index))
        else {
            self.error(span, "rydshift: a site of layouts its crate does not have");
            return Vec::new();
        };
        handed
            .iter()
            .map(|layout| {
                self.layout_value(layout, span)
                    .unwrap_or_else(|| self.js.undefined())
            })
            .collect()
    }

    /// What the record of `implementation` hands the function `function` it calls.
    pub(crate) fn member_layouts(
        &self,
        implementation: SymbolId,
        function: SymbolId,
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let site = self
            .krate
            .layouts_of(implementation.krate)
            .and_then(|layouts| layouts.member(implementation, function))
            .map(|index| LayoutSite {
                krate: implementation.krate,
                index,
            });
        self.site_layouts(site, span)
    }

    /// `layout` as the code it is handed on in holds it.
    pub(crate) fn layout_value(
        &self,
        layout: &ArgumentLayout,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        Some(match layout {
            ArgumentLayout::Known(known) => self.known_layout(known, span)?,
            ArgumentLayout::Need(index) => self.js.ident(&Positional::Layout.name(*index)),
            ArgumentLayout::Requirement(index) => self.js.ident(&Positional::Required.name(*index)),
            ArgumentLayout::Framed { member, position } => self.js.call(
                self.runtime_member(RuntimeValue::Layouts, "framed"),
                vec![
                    self.js.string(&rydshift_ir::layout::frame_key(*member)),
                    self.js.number(f64::from(u32::try_from(*position).ok()?)),
                ],
            ),
            ArgumentLayout::Unknown => self.js.undefined(),
            ArgumentLayout::Unread => self.unread_layout(),
            ArgumentLayout::Composed(composed) => self.identified_layout(composed, span)?,
            ArgumentLayout::Tabled(key) => self.tabled_layout(key, span)?,
        })
    }

    pub(crate) fn known_layout(
        &self,
        layout: &TypeLayout,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let mut fields = self.memory_fields(&layout.memory, span)?;
        fields.extend([
            (SortLayoutField::Copy.key(), js.bool(layout.copy)),
            (SortLayoutField::Freeze.key(), js.bool(layout.freeze)),
            (SortLayoutField::DropFree.key(), js.bool(layout.drop_free)),
            (SortLayoutField::Name.key(), js.string(&layout.name)),
            (
                SortLayoutField::Identity.key(),
                js.string(&layout.identity.to_string()),
            ),
            (
                SortLayoutField::Discriminant.key(),
                self.discriminant_reader(layout, span),
            ),
        ]);
        if let Some(measure) = &layout.measure {
            fields.push((
                SortLayoutField::Measure.key(),
                self.unsized_measure(measure, span)?,
            ));
        }
        Some(js.object(fields))
    }

    fn discriminant_reader(&self, layout: &TypeLayout, span: SpanId) -> JsExpression<'a> {
        let int = layout.discriminant.int;
        let int_type = Type::Int(int);
        let variants = layout.discriminant.variants.iter().map(|variant| {
            self.js.object([
                ("name".to_string(), self.js.string(&variant.name)),
                (
                    "value".to_string(),
                    self.literal(
                        &Literal::Int {
                            magnitude: variant.magnitude,
                            negative: variant.negative,
                        },
                        &int_type,
                        span,
                    ),
                ),
            ])
        });
        let namespace = RuntimeValue::of_int(int, self.program.integers);
        self.js.call(
            self.runtime_member(
                RuntimeValue::Discriminant,
                DiscriminantMember::Reader.as_str(),
            ),
            [
                self.js.array(variants),
                self.runtime_member(namespace, "Debug"),
                self.runtime_member(namespace, "Hash"),
            ],
        )
    }
}
