//! A call that hands, while it runs, the layouts of the own type parameters of the program's
//! methods the code it calls reaches (`rydshift_ir::body::Framing`), which that code's calls of them
//! hand none of: the call runs inside `LayoutFrames.framing`.

use rydshift_ir::expression::Expression;
use rydshift_ir::layout::frame_key;

use super::Lowering;
use crate::runtime::thrown::panics;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// `called`, the call `expression`, inside the frame of what it hands the methods that read
    /// one.
    pub(crate) fn framed_call(
        &mut self,
        called: SwiftExpression,
        expression: &'ir Expression,
    ) -> Option<SwiftExpression> {
        let span = expression.span;
        let module = self.module;
        let mut entries = Vec::new();
        for framing in self.body.framings(span) {
            let framed = module
                .context
                .krate
                .layouts_of(framing.member.krate)
                .is_some_and(|layouts| layouts.framed.contains(&framing.member));
            if !framed {
                continue;
            }
            let layouts = module
                .site_layouts(framing.site, span)?
                .iter()
                .enumerate()
                .map(|(position, layout)| {
                    // A parameter no type of the calling code gives fails where it is read.
                    if framing.absent.contains(&position) {
                        return Some(SwiftExpression::Literal(Literal::Nil));
                    }
                    let kind = module.layout_kind(layout, span)?;
                    Some(
                        Runtime::Layout(LayoutName::TabledLayout)
                            .value()
                            .call_labelled("of", SwiftExpression::Metatype(kind)),
                    )
                })
                .collect::<Option<Vec<_>>>()?;
            entries.push(SwiftExpression::Tuple(vec![
                SwiftExpression::Literal(Literal::String(frame_key(framing.member))),
                SwiftExpression::Array(layouts),
            ]));
        }
        if entries.is_empty() {
            return Some(called);
        }
        let output = self.ty(&expression.ty, span)?;
        Some(
            Runtime::Layout(LayoutName::LayoutFrames)
                .value()
                .member("framing")
                .call(vec![
                    SwiftExpression::Array(entries),
                    SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: Some(panics()),
                        output,
                        body: vec![Statement::Return(Some(called))],
                    },
                ])
                .tried(),
        )
    }
}
