//! Construction and inspection of `io::Error`.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::io::IoFunction;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn io_call(
        &mut self,
        function: IoFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let member = match function {
            IoFunction::New => "new",
            IoFunction::Other => "other",
            IoFunction::Kind => "kind",
            IoFunction::GetRef => "getRef",
            IoFunction::IntoInner => "intoInner",
        };
        if matches!(function, IoFunction::New | IoFunction::Other) {
            let values = self.operands(arguments.iter(), out)?;
            let (kind, error, source) = match (function, values.as_slice(), arguments) {
                (IoFunction::New, [kind, error], [_, source]) => {
                    (Some(kind.clone()), error.clone(), &source.ty)
                }
                (IoFunction::Other, [error], [source]) => (None, error.clone(), &source.ty),
                (IoFunction::New | IoFunction::Other, _, _) => {
                    self.module
                        .error(span, "rydshift: io::Error constructor without its error");
                    return None;
                }
                (IoFunction::Kind | IoFunction::GetRef | IoFunction::IntoInner, _, _) => {
                    return None;
                }
            };
            let boxed = self.boxed_error(error, source, &call.proofs, span, out)?;
            let mut made = Vec::new();
            if let Some(kind) = kind {
                made.push(kind);
            }
            made.push(boxed);
            return Some(Runtime::IoError.value().member(member).call(made));
        }
        Some(
            Runtime::IoError
                .value()
                .member(member)
                .call(self.operands(arguments.iter(), out)?),
        )
    }
}
