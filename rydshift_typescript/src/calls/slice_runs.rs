//! The functions of a slice that cut it into runs (`SliceRunsFunction`), each a function of the
//! runtime's `Vec` namespace handed the slice and what the call hands, and a chunk as an array
//! of the length the IR names for it.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::slice_runs::{RunsShape, SliceRunsFunction};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// `function` of the slice `values` begin with.
    pub(crate) fn slice_runs(
        &self,
        function: SliceRunsFunction,
        arguments: &[&Expression],
        mut values: Vec<JsExpression<'a>>,
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        if values.len() < arguments.len() {
            return self.rejected(
                span,
                "rydshift: runs of a slice handed what the runtime does not cut it by",
            );
        }
        match function.shape() {
            RunsShape::Sized
            | RunsShape::SizedMut
            | RunsShape::Predicate
            | RunsShape::PredicateMut
            | RunsShape::Remainder => {}
            RunsShape::Chunk | RunsShape::ChunkMut => {
                let receiver = arguments.first().map(|receiver| &receiver.ty);
                let Some(length) =
                    receiver.and_then(|receiver| function.array_length(output, receiver))
                else {
                    return self.rejected(
                        span,
                        "rydshift: a chunk of a slice as an array, of a result that holds no array",
                    );
                };
                let Some(count) = self.array_length(length, span) else {
                    return self.js.undefined();
                };
                values.push(count);
            }
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, function.runtime_name()),
            values,
        )
    }
}
