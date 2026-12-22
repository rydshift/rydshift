//! Boxes whose addresses the crate reads: a box of a value TypeScript holds by value is a cell,
//! with an address of its own, and a box of a zero-sized value lies at its alignment.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;

/// A box of `held`.
fn boxed(held: &Type) -> Type {
    Type::Std(StdType::Box, vec![held.clone()].into())
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether a box of `held` is a cell, which has an address of its own: where TypeScript holds
    /// `held` by value and the crate reads the address of such a box. Generic code holds a box as
    /// its value, whatever it holds.
    pub(crate) fn celled_box(&self, held: &Type) -> bool {
        !matches!(
            held,
            Type::Str
                | Type::Slice(_)
                | Type::TraitObject(_)
                | Type::Function { .. }
                | Type::Parameter(_)
                | Type::Projection { .. }
        ) && self.held_by_value(held)
            && self.addressed.own().holds(&boxed(held))
    }

    /// Whether `ty` is a box that is a cell.
    pub(crate) fn celled_box_type(&self, ty: &Type) -> bool {
        matches!(ty, Type::Std(StdType::Box, held) if held.first().is_some_and(|held| self.celled_box(held)))
    }

    /// Whether the crate reads the address of any box, which its boxes are made to have.
    pub(crate) fn reads_box_addresses(&self) -> bool {
        self.addressed
            .own()
            .types()
            .iter()
            .any(|ty| matches!(ty, Type::Std(StdType::Box, _)))
    }

    /// `Box::new(value)`, of a value of `held` and of the layout `layouts` hands: in a crate that
    /// reads the addresses of boxes, a cell where it is one, and of a zero-sized value at its
    /// alignment.
    pub(crate) fn made_box(
        &self,
        value: JsExpression<'a>,
        held: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !self.reads_box_addresses() {
            return value;
        }
        let celled = self.celled_box(held);
        let object = !self.held_by_value(held) || matches!(held, Type::Function { .. });
        let Some(layout) = layouts.and_then(|site| self.krate.known_layout(site)) else {
            // Generic code is handed no layout of what it boxes.
            self.unplaced(&boxed(held), span);
            return value;
        };
        let align = self.js.bigint(&layout.memory.align.to_string());
        match (layout.memory.size == 0, celled, object) {
            (true, true, _) => self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "danglingCell"),
                [value, align],
            ),
            (true, false, true) => self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "danglingObject"),
                [value, align],
            ),
            (false, true, _) => self.js.call(self.runtime(RuntimeValue::CellRef), [value]),
            (true | false, false, _) => value,
        }
    }
}
