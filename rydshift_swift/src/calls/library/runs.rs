//! The library's functions that cut a slice into runs: by a size counted from its end, between
//! the elements a predicate matches, its first or last elements as an array of the length the
//! call's result names, all of it as such arrays, and a slice of arrays as what they hold. A shared slice's are statics of `Slices`; a mutable one's, methods of
//! the runtime's `MutSlice`.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::slice_runs::{RunsShape, SliceRunsFunction};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::pieces::element;
use crate::body::Lowering;
use crate::calls::iterators::owning::tracking;
use crate::runtime::{MODULE, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// The runs `function` makes of the slice `arguments` begin with.
    pub(in crate::calls) fn slice_runs(
        &mut self,
        function: SliceRunsFunction,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?;
        let slices = |lowering: &mut Self| -> Option<SwiftExpression> {
            let Some(held) = arguments.first().and_then(|slice| element(&slice.ty)) else {
                // rustc makes the receiver the slice the method is of, through `Deref` or
                // unsizing.
                lowering
                    .module
                    .error(span, "rydshift: runs of what rustc made no slice");
                return None;
            };
            Some(SwiftExpression::TypeName(
                Runtime::Slices.ty(vec![lowering.ty(held, span)?]),
            ))
        };
        let predicate = |lowering: &Self, values: &mut Vec<SwiftExpression>| -> Option<()> {
            let Some(last) = values.pop() else {
                lowering
                    .module
                    .error(span, "rydshift: a split of a slice without its predicate");
                return None;
            };
            let named = SwiftType::Named {
                path: vec![MODULE.to_owned(), "SlicePredicate".to_owned()],
                arguments: Vec::new(),
            };
            // One that tracks its caller is handed the line of each of the library's calls.
            values.push(if arguments.last().is_some_and(tracking) {
                SwiftExpression::Name(format!("{MODULE}.sitedPredicate")).call(vec![last])
            } else {
                SwiftExpression::TypeName(named).call(vec![last])
            });
            Some(())
        };
        let name = function.runtime_name();
        match function.shape() {
            // The exact runs keep what they leave over, which they never give.
            RunsShape::Remainder => {
                let Some(runs) = values.into_iter().next() else {
                    self.module.error(
                        span,
                        "rydshift: the remainder of exact runs without the runs",
                    );
                    return None;
                };
                Some(runs.member(name).call(Vec::new()))
            }
            RunsShape::Sized => Some(slices(self)?.member(name).call(values).tried()),
            RunsShape::SizedMut => {
                let mut values = values.into_iter();
                let Some(receiver) = values.next() else {
                    self.module
                        .error(span, "rydshift: runs of a slice without the slice");
                    return None;
                };
                Some(receiver.member(name).call(values.collect()).tried())
            }
            RunsShape::Predicate => {
                predicate(self, &mut values)?;
                Some(slices(self)?.member(name).call(values))
            }
            RunsShape::PredicateMut => {
                predicate(self, &mut values)?;
                let mut values = values.into_iter();
                let Some(receiver) = values.next() else {
                    self.module
                        .error(span, "rydshift: a split of a slice without the slice");
                    return None;
                };
                Some(receiver.member(name).call(values.collect()))
            }
            RunsShape::Chunk | RunsShape::ChunkMut => {
                let receiver = arguments.first().map(|receiver| &receiver.ty);
                let Some(length) =
                    receiver.and_then(|receiver| function.array_length(output, receiver))
                else {
                    self.module.error(
                        span,
                        "rydshift: a chunk of a slice as an array, of a result that holds no array",
                    );
                    return None;
                };
                values.push(self.array_length_value(length, span, out)?);
                let called = if function.shape() == RunsShape::Chunk {
                    slices(self)?.member(name).call(values)
                } else {
                    let mut values = values.into_iter();
                    let Some(receiver) = values.next() else {
                        self.module
                            .error(span, "rydshift: a chunk of a slice without the slice");
                        return None;
                    };
                    receiver.member(name).call(values.collect())
                };
                // Arrays of a length of zero panic at the caller.
                Some(if function.checks_length() {
                    called.tried()
                } else {
                    called
                })
            }
        }
    }
}
