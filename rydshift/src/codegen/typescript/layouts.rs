//! The layouts generic code is handed (`ir/layout.rs`): a function or the record of an impl
//! takes one parameter for each layout it needs, and a site hands on what the resolver settled.

use oxc_ast::ast::Expression as JsExpression;

use super::TsCodegen;
use super::js::Param as JsParam;
use super::names::Positional;
use super::runtime::RuntimeType;
use super::runtime::vec::SortLayoutField;
use crate::ir::layout::{ArgumentLayout, LayoutSite, TypeLayout};
use crate::ir::symbol::{SpanId, SymbolId};

impl<'a> TsCodegen<'_, 'a> {
    /// The layout parameters of the function or the record of the impl `symbol`.
    pub(in crate::codegen::typescript) fn bind_layouts(
        &self,
        symbol: SymbolId,
    ) -> Vec<JsParam<'a>> {
        let Some(layouts) = self.krate.layouts_of(symbol.krate) else {
            return Vec::new();
        };
        layouts
            .needs(symbol)
            .iter()
            .enumerate()
            .map(|(index, hard)| {
                let layout = self.runtime_type(RuntimeType::SortLayout);
                JsParam {
                    name: Positional::Layout.name(index),
                    // A layout only a hash map's growth reads may be missing.
                    ty: Some(if *hard {
                        layout
                    } else {
                        self.js.ty_union(vec![layout, self.js.ty_undefined()])
                    }),
                    optional: false,
                }
            })
            .collect()
    }

    /// What a site hands on.
    pub(in crate::codegen::typescript) fn site_layouts(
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
            .map(|layout| self.layout_value(layout))
            .collect()
    }

    /// What the record of `implementation` hands the function `function` it calls.
    pub(in crate::codegen::typescript) fn member_layouts(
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

    fn layout_value(&self, layout: &ArgumentLayout) -> JsExpression<'a> {
        match layout {
            ArgumentLayout::Known(known) => self.known_layout(known),
            ArgumentLayout::Need(index) => self.js.ident(&Positional::Layout.name(*index)),
            ArgumentLayout::Unknown => self.js.undefined(),
        }
    }

    fn known_layout(&self, layout: &TypeLayout) -> JsExpression<'a> {
        let js = &self.js;
        js.object([
            (
                SortLayoutField::Size.as_str().to_string(),
                js.number(layout.size.to_string().parse().unwrap_or_default()),
            ),
            (
                SortLayoutField::Copy.as_str().to_string(),
                js.bool(layout.copy),
            ),
            (
                SortLayoutField::Freeze.as_str().to_string(),
                js.bool(layout.freeze),
            ),
            (
                SortLayoutField::Name.as_str().to_string(),
                js.string(&layout.name),
            ),
        ])
    }
}
