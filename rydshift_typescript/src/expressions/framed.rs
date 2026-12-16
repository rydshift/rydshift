//! A call that hands, while it runs, the layouts of the own type parameters of the program's
//! methods the code it calls reaches (`rydshift_ir::body::Framing`), which that code's calls of them
//! hand none of: the call runs inside `Layouts.framing`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::layout::frame_key;
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// `called`, the call at `span`, inside the frame of what it hands the methods that read one.
    pub(crate) fn framed_call(&self, called: JsExpression<'a>, span: SpanId) -> JsExpression<'a> {
        let Some(body) = self.body.get() else {
            return called;
        };
        let js = &self.js;
        let entries: Vec<JsExpression<'a>> = body
            .framings(span)
            .filter(|framing| {
                self.krate
                    .layouts_of(framing.member.krate)
                    .is_some_and(|layouts| layouts.framed.contains(&framing.member))
            })
            .map(|framing| {
                let layouts = self
                    .site_layouts(Some(framing.site), span)
                    .into_iter()
                    .enumerate()
                    .map(|(position, layout)| {
                        if framing.absent.contains(&position) {
                            self.unframed_layout()
                        } else {
                            layout
                        }
                    });
                js.array([
                    js.string(&frame_key(framing.member)),
                    js.array(layouts),
                ])
            })
            .collect();
        if entries.is_empty() {
            return called;
        }
        js.call(
            self.runtime_member(RuntimeValue::Layouts, "framing"),
            vec![js.array(entries), js.arrow_expr(Vec::new(), called)],
        )
    }
}
