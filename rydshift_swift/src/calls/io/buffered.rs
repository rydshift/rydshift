//! Calls of buffered io: a `BufReader`, a `BufWriter` or a `LineWriter` made, asked what it holds
//! and given back, a writer made with the witness of the writer it wraps, which its drop flushes
//! through, and what the errors of a writer given back hold.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::io_buffered::BufferedFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::library::called::{Called, Panics};
use super::{Lent, lent_held};
use crate::body::Lowering;
use crate::runtime::{Reading, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement};

/// The type of the receiver a function of `function`'s takes.
const fn buffered_type(function: BufferedFunction) -> StdType {
    match function {
        BufferedFunction::ReaderNew
        | BufferedFunction::ReaderWithCapacity
        | BufferedFunction::ReaderGetRef
        | BufferedFunction::ReaderGetMut
        | BufferedFunction::ReaderBuffer
        | BufferedFunction::ReaderCapacity
        | BufferedFunction::ReaderIntoInner
        | BufferedFunction::ReaderSeekRelative
        | BufferedFunction::ReaderPeek => StdType::BufReader,
        BufferedFunction::WriterNew
        | BufferedFunction::WriterWithCapacity
        | BufferedFunction::WriterIntoInner
        | BufferedFunction::WriterIntoParts
        | BufferedFunction::WriterGetRef
        | BufferedFunction::WriterGetMut
        | BufferedFunction::WriterBuffer
        | BufferedFunction::WriterCapacity => StdType::BufWriter,
        BufferedFunction::LineWriterNew
        | BufferedFunction::LineWriterWithCapacity
        | BufferedFunction::LineWriterGetRef
        | BufferedFunction::LineWriterGetMut
        | BufferedFunction::LineWriterIntoInner => StdType::LineWriter,
        BufferedFunction::IntoInnerErrorError
        | BufferedFunction::IntoInnerErrorIntoInner
        | BufferedFunction::IntoInnerErrorIntoError
        | BufferedFunction::IntoInnerErrorIntoParts => StdType::IntoInnerError,
        BufferedFunction::WriterPanickedIntoInner => StdType::WriterPanicked,
    }
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn buffered_call(
        &mut self,
        function: BufferedFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let held = buffered_type(function);
        let method = |member: &'static str, panics: Panics| (Called::Method(member), panics);
        let reader = |member: &'static str| {
            (
                Called::Made(Runtime::Reading(Reading::BufReader), member),
                Panics::Never,
            )
        };
        let (called, panics) = match function {
            BufferedFunction::ReaderNew => reader("new"),
            BufferedFunction::ReaderWithCapacity => reader("withCapacity"),
            BufferedFunction::WriterNew => {
                return self.writer_made((Reading::BufWriter, "new"), call, arguments, span, out);
            }
            BufferedFunction::WriterWithCapacity => {
                return self.writer_made(
                    (Reading::BufWriter, "withCapacity"),
                    call,
                    arguments,
                    span,
                    out,
                );
            }
            BufferedFunction::LineWriterNew => {
                return self.writer_made((Reading::LineWriter, "new"), call, arguments, span, out);
            }
            BufferedFunction::LineWriterWithCapacity => {
                return self.writer_made(
                    (Reading::LineWriter, "withCapacity"),
                    call,
                    arguments,
                    span,
                    out,
                );
            }
            BufferedFunction::ReaderGetRef
            | BufferedFunction::WriterGetRef
            | BufferedFunction::LineWriterGetRef => method("getRef", Panics::Never),
            // A `&mut` of what is an object is the object, and otherwise its place.
            BufferedFunction::ReaderGetMut
            | BufferedFunction::WriterGetMut
            | BufferedFunction::LineWriterGetMut => match lent_held(arguments, held, 0) {
                Lent::Object => method("getRef", Panics::Never),
                Lent::Place => method("getMut", Panics::Never),
            },
            BufferedFunction::ReaderBuffer | BufferedFunction::WriterBuffer => {
                method("buffer", Panics::Never)
            }
            BufferedFunction::ReaderCapacity | BufferedFunction::WriterCapacity => {
                method("capacity", Panics::Never)
            }
            BufferedFunction::ReaderIntoInner
            | BufferedFunction::IntoInnerErrorIntoInner
            | BufferedFunction::WriterPanickedIntoInner => method("intoInner", Panics::Never),
            // What is buffered is flushed first, through the writer, which may panic.
            BufferedFunction::WriterIntoInner | BufferedFunction::LineWriterIntoInner => {
                method("intoInner", Panics::May)
            }
            BufferedFunction::WriterIntoParts | BufferedFunction::IntoInnerErrorIntoParts => {
                method("intoParts", Panics::Never)
            }
            BufferedFunction::IntoInnerErrorError => method("error", Panics::Never),
            BufferedFunction::ReaderSeekRelative => {
                let mut values = self.operands(arguments.iter(), out)?;
                values.push(self.io_witness(
                    call,
                    StdTrait::Seek,
                    "rydshift: a reader's `seek_relative` without its reader's `Seek`",
                    span,
                )?);
                return self.runtime_call_values(
                    Called::Method("seekRelative"),
                    Panics::May,
                    values,
                    span,
                );
            }
            // The bytes ahead, read until the buffer holds them through the witness of reading
            // what it wraps.
            BufferedFunction::ReaderPeek => {
                let mut values = self.operands(arguments.iter(), out)?;
                values.push(self.io_witness(
                    call,
                    StdTrait::IoRead,
                    "rydshift: a reader's `peek` without its reader's `Read`",
                    span,
                )?);
                return self.runtime_call_values(Called::Method("peek"), Panics::May, values, span);
            }
            // The writer is dropped as the error is taken out, which may panic.
            BufferedFunction::IntoInnerErrorIntoError => {
                let mut values = self.operands(arguments.iter(), out)?;
                let Some(writer) = held_writer(arguments) else {
                    self.module
                        .error(span, "rydshift: `IntoInnerError::into_error` of no writer");
                    return None;
                };
                values.push(SwiftExpression::Metatype(
                    self.module.drop_glue_type(writer, span)?,
                ));
                return self.runtime_call_values(
                    Called::Method("intoError"),
                    Panics::May,
                    values,
                    span,
                );
            }
        };
        self.runtime_call(called, panics, arguments, span, out)
    }

    /// A `BufWriter` or a `LineWriter` made: handed the witness of `Write` of the writer it wraps,
    /// which its writes and its drop reach that writer by.
    fn writer_made(
        &mut self,
        (made, member): (Reading, &'static str),
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?;
        values.push(self.io_witness(
            call,
            StdTrait::IoWrite,
            "rydshift: a buffered writer made without its writer's `Write`",
            span,
        )?);
        self.runtime_call_values(
            Called::Made(Runtime::Reading(made), member),
            Panics::May,
            values,
            span,
        )
    }
}

/// The writer an `IntoInnerError` receiver holds.
fn held_writer(arguments: &[Expression]) -> Option<&Type> {
    let receiver = arguments.first()?;
    let Type::Std(StdType::IntoInnerError, held) = receiver.ty.peel_references() else {
        return None;
    };
    held.first()
}
