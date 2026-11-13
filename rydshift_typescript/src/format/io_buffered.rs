//! Calls of buffered io: a `BufReader`, a `BufWriter` or a `LineWriter` made, asked what it holds
//! and given back, a writer made with the record of the writer it wraps, which its drop flushes
//! through, and what the errors of a writer given back hold; and the buffers of vectored io.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::io_buffered::BufferedFunction;
use rydshift_ir::std_item::io_slices::IoSliceFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;

/// The runtime namespace a function of `function`'s type is of.
const fn buffered_namespace(function: BufferedFunction) -> RuntimeValue {
    match function {
        BufferedFunction::ReaderNew
        | BufferedFunction::ReaderWithCapacity
        | BufferedFunction::ReaderGetRef
        | BufferedFunction::ReaderGetMut
        | BufferedFunction::ReaderBuffer
        | BufferedFunction::ReaderCapacity
        | BufferedFunction::ReaderIntoInner
        | BufferedFunction::ReaderSeekRelative
        | BufferedFunction::ReaderPeek => RuntimeValue::BufReader,
        BufferedFunction::WriterNew
        | BufferedFunction::WriterWithCapacity
        | BufferedFunction::WriterIntoInner
        | BufferedFunction::WriterIntoParts
        | BufferedFunction::WriterGetRef
        | BufferedFunction::WriterGetMut
        | BufferedFunction::WriterBuffer
        | BufferedFunction::WriterCapacity => RuntimeValue::BufWriter,
        BufferedFunction::LineWriterNew
        | BufferedFunction::LineWriterWithCapacity
        | BufferedFunction::LineWriterGetRef
        | BufferedFunction::LineWriterGetMut
        | BufferedFunction::LineWriterIntoInner => RuntimeValue::LineWriter,
        BufferedFunction::IntoInnerErrorError
        | BufferedFunction::IntoInnerErrorIntoInner
        | BufferedFunction::IntoInnerErrorIntoError
        | BufferedFunction::IntoInnerErrorIntoParts => RuntimeValue::IntoInnerError,
        BufferedFunction::WriterPanickedIntoInner => RuntimeValue::WriterPanicked,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn buffered_call(
        &self,
        function: BufferedFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let namespace = buffered_namespace(function);
        let call = |member: &str, handed: Vec<JsExpression<'a>>| {
            self.js.call(self.runtime_member(namespace, member), handed)
        };
        let record_of = |trait_id: StdTrait| {
            impls
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(trait_id))
                .and_then(|proof| self.runtime_record(proof, span))
        };
        // What the reader or writer of the receiver wraps, the first argument of its type.
        let wrapped = || {
            let receiver = arguments.first()?;
            let Type::Std(_, held) = receiver.ty.peel_references() else {
                return None;
            };
            held.first().cloned()
        };
        // A `&mut` of what is no object is the place of what it wraps.
        let mutable = |values: std::vec::IntoIter<JsExpression<'a>>| {
            let boxed = wrapped().is_some_and(|held| self.reference_is_boxed(&held));
            call(if boxed { "getMutRef" } else { "getRef" }, values.collect())
        };
        match function {
            BufferedFunction::ReaderNew | BufferedFunction::ReaderWithCapacity => {
                let member = if function == BufferedFunction::ReaderNew {
                    "new"
                } else {
                    "withCapacity"
                };
                call(member, values.collect())
            }
            BufferedFunction::ReaderGetRef
            | BufferedFunction::WriterGetRef
            | BufferedFunction::LineWriterGetRef => call("getRef", values.collect()),
            BufferedFunction::ReaderGetMut
            | BufferedFunction::WriterGetMut
            | BufferedFunction::LineWriterGetMut => mutable(values),
            BufferedFunction::ReaderBuffer | BufferedFunction::WriterBuffer => {
                call("buffer", values.collect())
            }
            BufferedFunction::ReaderCapacity | BufferedFunction::WriterCapacity => {
                call("capacity", values.collect())
            }
            BufferedFunction::ReaderIntoInner
            | BufferedFunction::WriterIntoInner
            | BufferedFunction::LineWriterIntoInner
            | BufferedFunction::IntoInnerErrorIntoInner
            | BufferedFunction::WriterPanickedIntoInner => call("intoInner", values.collect()),
            // Within what is read ahead, moved there; past it, a seek through the record of
            // seeking a reader of what it wraps.
            BufferedFunction::ReaderSeekRelative => {
                let (Some(seek), Some(held)) = (record_of(StdTrait::Seek), wrapped()) else {
                    return self.rejected(
                        span,
                        "rydshift: a reader's `seek_relative` without its reader's `Seek`",
                    );
                };
                let record = call("Seek", vec![seek, self.reach(&held)]);
                call("seekRelative", values.chain([record]).collect())
            }
            // The bytes ahead, read until the buffer holds them through the record of reading
            // what it wraps.
            BufferedFunction::ReaderPeek => {
                let (Some(read), Some(held)) = (record_of(StdTrait::IoRead), wrapped()) else {
                    return self.rejected(
                        span,
                        "rydshift: a reader's `peek` without its reader's `Read`",
                    );
                };
                call("peek", values.chain([read, self.reach(&held)]).collect())
            }
            BufferedFunction::WriterNew
            | BufferedFunction::WriterWithCapacity
            | BufferedFunction::LineWriterNew
            | BufferedFunction::LineWriterWithCapacity => {
                let Some(write) = record_of(StdTrait::IoWrite) else {
                    return self.rejected(
                        span,
                        "rydshift: a buffered writer made without its writer's `Write`",
                    );
                };
                // The writer it wraps is the last operand, after a capacity where it has one.
                let Some(writer) = arguments.last().map(|inner| &inner.ty) else {
                    return self.rejected(span, "rydshift: a buffered writer of no writer");
                };
                let member = if matches!(
                    function,
                    BufferedFunction::WriterNew | BufferedFunction::LineWriterNew
                ) {
                    "new"
                } else {
                    "withCapacity"
                };
                call(member, values.chain([write, self.reach(writer)]).collect())
            }
            BufferedFunction::WriterIntoParts | BufferedFunction::IntoInnerErrorIntoParts => {
                call("intoParts", values.collect())
            }
            BufferedFunction::IntoInnerErrorError => call("error", values.collect()),
            // The writer is dropped as the error is taken out.
            BufferedFunction::IntoInnerErrorIntoError => {
                let glue = wrapped().and_then(|writer| self.drop_function(&writer));
                call("intoError", values.chain(glue).collect())
            }
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// A function of a buffer of vectored io, which is the slice of bytes it views: made of one and
    /// given back as one as it is, and moved past bytes through the place of it.
    pub(super) fn io_slice_call(
        &self,
        function: IoSliceFunction,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let member = match function {
            IoSliceFunction::New
            | IoSliceFunction::MutNew
            | IoSliceFunction::AsSlice
            | IoSliceFunction::MutIntoSlice => {
                return values.next().unwrap_or_else(|| {
                    self.rejected(span, "rydshift: a buffer of vectored io of no slice")
                });
            }
            IoSliceFunction::Advance => "ioSliceAdvance",
            IoSliceFunction::MutAdvance => "ioSliceMutAdvance",
            IoSliceFunction::AdvanceSlices => "ioSlicesAdvance",
            IoSliceFunction::MutAdvanceSlices => "ioSlicesMutAdvance",
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Io, member),
            values.collect::<Vec<_>>(),
        )
    }
}
