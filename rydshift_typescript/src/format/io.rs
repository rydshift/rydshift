//! Calls that construct and inspect `io::Error`, and that write to a standard stream.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::io::{IoFunction, IoStream, IoWriteMethod};
use rydshift_ir::symbol::SpanId;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::runtime::RuntimeValue;
use super::super::runtime::ordering::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn io_call(
        &self,
        function: IoFunction,
        impls: &[Proof],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let method = match function {
            IoFunction::New => "newError",
            IoFunction::Other => "other",
            IoFunction::Kind => "kind",
            IoFunction::GetRef => "getRef",
            IoFunction::IntoInner => "intoInner",
            // A handle of a stream, and its lock, are nothing of their own: what makes one is
            // still evaluated.
            IoFunction::Stream(_) => return self.js.undefined(),
            IoFunction::Lock(_) => {
                return values.next().map_or_else(
                    || self.js.undefined(),
                    |writer| {
                        if is_inert(&writer) {
                            self.js.undefined()
                        } else {
                            self.js.sequence([writer, self.js.undefined()])
                        }
                    },
                );
            }
            IoFunction::Write(stream, written) => {
                let method = match written {
                    IoWriteMethod::Write => "writeCount",
                    IoWriteMethod::WriteFmt => "writeFmt",
                    IoWriteMethod::WriteAll => "writeBytes",
                    IoWriteMethod::Flush => "flush",
                };
                let error = self.js.bool(stream == IoStream::Err);
                return self.js.call(
                    self.runtime_member(RuntimeValue::Io, method),
                    values.chain(std::iter::once(error)),
                );
            }
        };
        if matches!(function, IoFunction::New | IoFunction::Other) {
            let kind = (function == IoFunction::New)
                .then(|| values.next())
                .flatten();
            let Some(error) = values.next() else {
                return self.rejected(span, "rydshift: io::Error constructor without its error");
            };
            let Some(from) = impls
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Into))
                .and_then(|proof| {
                    proof
                        .nested
                        .iter()
                        .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::From))
                })
            else {
                return self.rejected(
                    span,
                    "rydshift: io::Error constructor without its Into proof",
                );
            };
            let Some(record) = self.trait_record(from, span) else {
                return self.js.undefined();
            };
            let dynamic = self
                .js
                .call(self.js.member(record, TraitMethod::From.as_str()), [error]);
            let arguments = if let Some(kind) = kind {
                vec![kind, dynamic]
            } else {
                vec![dynamic]
            };
            return self
                .js
                .call(self.runtime_member(RuntimeValue::Io, method), arguments);
        }
        self.js
            .call(self.runtime_member(RuntimeValue::Io, method), values)
    }
}
