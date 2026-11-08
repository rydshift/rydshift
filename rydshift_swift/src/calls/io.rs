//! Construction and inspection of `io::Error`, and writes to a standard stream.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::io::{IoFunction, IoStream, IoWriteMethod};
use rydshift_ir::symbol::SpanId;

use super::library::called::Panics;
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
            IoFunction::Stream(_) | IoFunction::Lock(_) | IoFunction::Write(..) => {
                return self.stream_call(function, arguments, out);
            }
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
                (
                    IoFunction::Kind
                    | IoFunction::GetRef
                    | IoFunction::IntoInner
                    | IoFunction::Stream(_)
                    | IoFunction::Lock(_)
                    | IoFunction::Write(..),
                    _,
                    _,
                ) => {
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

    /// A handle of a standard stream, its lock, or a write to it: the runtime's, handed what
    /// stands for the writer, which is evaluated and names the stream alone.
    fn stream_call(
        &mut self,
        function: IoFunction,
        arguments: &'ir [Expression],
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (member, panics) = match function {
            IoFunction::Stream(IoStream::Out) => ("stdout", Panics::Never),
            IoFunction::Stream(IoStream::Err) => ("stderr", Panics::Never),
            IoFunction::Lock(IoStream::Out) => ("lockStdout", Panics::Never),
            IoFunction::Lock(IoStream::Err) => ("lockStderr", Panics::Never),
            IoFunction::Write(IoStream::Out, IoWriteMethod::Write) => ("stdoutWrite", Panics::May),
            IoFunction::Write(IoStream::Err, IoWriteMethod::Write) => {
                ("stderrWrite", Panics::Never)
            }
            IoFunction::Write(IoStream::Out, IoWriteMethod::WriteFmt) => {
                ("stdoutWriteFmt", Panics::May)
            }
            IoFunction::Write(IoStream::Err, IoWriteMethod::WriteFmt) => {
                ("stderrWriteFmt", Panics::May)
            }
            IoFunction::Write(IoStream::Out, IoWriteMethod::WriteAll) => {
                ("stdoutWriteAll", Panics::May)
            }
            IoFunction::Write(IoStream::Err, IoWriteMethod::WriteAll) => {
                ("stderrWriteAll", Panics::Never)
            }
            IoFunction::Write(IoStream::Out, IoWriteMethod::Flush) => {
                ("stdoutFlush", Panics::Never)
            }
            IoFunction::Write(IoStream::Err, IoWriteMethod::Flush) => {
                ("stderrFlush", Panics::Never)
            }
            IoFunction::New
            | IoFunction::Other
            | IoFunction::Kind
            | IoFunction::GetRef
            | IoFunction::IntoInner => return None,
        };
        let call = Runtime::Io
            .value()
            .member(member)
            .call(self.operands(arguments.iter(), out)?);
        Some(match panics {
            Panics::May => call.tried(),
            Panics::Never => call,
        })
    }
}
