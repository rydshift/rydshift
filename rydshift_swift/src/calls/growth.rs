//! What a vector made at a call grows by: its elements' layout, which the call's site hands on
//! (`rydshift_ir::layout`), as the runtime's `VecGrowth` reads it.

use rydshift_ir::layout::{ArgumentLayout, LayoutSite};
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Type as SwiftType};

impl Lowering<'_, '_> {
    /// The growth of each vector the call whose site is `layouts` makes, in order.
    pub(super) fn vec_growths(
        &self,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let Some(site) = layouts else {
            self.module.error(
                span,
                "rydshift: a vector made without the layout it grows by",
            );
            return None;
        };
        let Some(handed) = self
            .module
            .context
            .krate
            .layouts_of(site.krate)
            .and_then(|layouts| layouts.site(site.index))
        else {
            self.module
                .error(span, "rydshift: a site of layouts its crate does not have");
            return None;
        };
        handed
            .iter()
            .map(|layout| self.module.vec_growth(layout, span))
            .collect()
    }

    /// The growth of the one vector the call whose site is `layouts` makes.
    pub(super) fn vec_growth(
        &self,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let growths = self.vec_growths(layouts, span)?;
        let Some(growth) = growths.into_iter().next() else {
            self.module.error(
                span,
                "rydshift: a vector made without the layout it grows by",
            );
            return None;
        };
        Some(growth)
    }
}

impl crate::SwiftCodegen<'_> {
    /// `layout` as a vector's growth: its size and alignment where the code knows them, what
    /// generic code is handed otherwise, and none where nothing can hand it.
    pub(crate) fn vec_growth(
        &self,
        layout: &ArgumentLayout,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let growth = SwiftExpression::TypeName(Runtime::VecGrowth.ty(Vec::new()));
        let integer = |value: u64| {
            Argument::unlabelled(SwiftExpression::Typed {
                literal: Literal::Integer {
                    magnitude: u128::from(value),
                    negative: false,
                },
                ty: SwiftType::named("Swift", &["Int"]),
            })
        };
        Some(match layout {
            ArgumentLayout::Known(known) => growth.call_with(vec![
                Argument {
                    label: Some("size".to_owned()),
                    ..integer(known.memory.size)
                },
                Argument {
                    label: Some("align".to_owned()),
                    ..integer(known.memory.align)
                },
            ]),
            // Nothing reads the layout of a type that does not exist where it is handed.
            ArgumentLayout::Unknown | ArgumentLayout::Unread => growth.member("unknown"),
            ArgumentLayout::Need(_)
            | ArgumentLayout::Requirement(_)
            | ArgumentLayout::Composed(_)
            | ArgumentLayout::Tabled(_)
            | ArgumentLayout::Framed { .. } => growth.call(vec![SwiftExpression::Metatype(
                self.growth_kind(layout, span)?,
            )]),
        })
    }
}
