//! Construction and inspection of `io::Error`, writes to a standard stream, a cursor, `Take` and
//! `Chain`, the library's readers and writers of nothing, and `io::copy` and
//! `io::read_to_string`.

use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::io::{CopyReader, CopyWriter, IoFunction, IoStream, IoWriteMethod};
use rydshift_ir::std_item::io_slices::IoSliceFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::{Reading, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::{changed_in_place, mutable_reference_is_object};

mod borrowed;
mod buffered;

const COPY_IMPL: &str =
    "rydshift: `io::copy` or `io::read_to_string` without its reader's or writer's impl";

/// What a `&mut` of what a cursor or an adapter holds is: the object itself, or its place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lent {
    Object,
    Place,
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn io_call(
        &mut self,
        function: IoFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let reading = |reading: Reading| Runtime::Reading(reading).value();
        match function {
            IoFunction::New => self.io_error_made("new", true, call, arguments, span, out),
            IoFunction::Other => self.io_error_made("other", false, call, arguments, span, out),
            IoFunction::Kind => self.runtime_call(
                Called::Made(Runtime::IoError, "kind"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::RawOsError => self.runtime_call(
                Called::Made(Runtime::IoError, "rawOsError"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::FromRawOsError => self.runtime_call(
                Called::Made(Runtime::IoError, "fromRawOsError"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::LastOsError => self.runtime_call(
                Called::Made(Runtime::IoError, "lastOsError"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::GetRef => self.runtime_call(
                Called::Made(Runtime::IoError, "getRef"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::GetMut => self.runtime_call(
                Called::Made(Runtime::IoError, "getMut"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::IntoInner => self.runtime_call(
                Called::Made(Runtime::IoError, "intoInner"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::Stream(IoStream::Out) => {
                self.stream_call("stdout", Panics::Never, arguments, out)
            }
            IoFunction::Stdin => self.stream_call("stdin", Panics::Never, arguments, out),
            IoFunction::StdinLock => self.stream_call("lockStdin", Panics::Never, arguments, out),
            IoFunction::StdinReadLine => {
                self.stream_call("stdinReadLine", Panics::May, arguments, out)
            }
            IoFunction::StdinLines => self.stream_call("stdinLines", Panics::Never, arguments, out),
            IoFunction::Stream(IoStream::Err) => {
                self.stream_call("stderr", Panics::Never, arguments, out)
            }
            IoFunction::Lock(IoStream::Out) => {
                self.stream_call("lockStdout", Panics::Never, arguments, out)
            }
            IoFunction::Lock(IoStream::Err) => {
                self.stream_call("lockStderr", Panics::Never, arguments, out)
            }
            IoFunction::Write(stream, method) => {
                let (member, panics) = stream_write(stream, method);
                self.stream_call(member, panics, arguments, out)
            }
            IoFunction::CursorNew => self.constructed(reading(Reading::Cursor), arguments, out),
            IoFunction::CursorPosition | IoFunction::TakePosition => self.runtime_call(
                Called::Method("position"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::CursorSetPosition => self.runtime_call(
                Called::Method("setPosition"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::CursorGetRef | IoFunction::TakeGetRef | IoFunction::ChainGetRef => self
                .runtime_call(
                    Called::Method("getRef"),
                    Panics::Never,
                    arguments,
                    span,
                    out,
                ),
            IoFunction::CursorIntoInner
            | IoFunction::TakeIntoInner
            | IoFunction::ChainIntoInner => self.runtime_call(
                Called::Method("intoInner"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::CursorGetMut => {
                let member = match lent_held(arguments, StdType::Cursor, 0) {
                    Lent::Object => "getRef",
                    Lent::Place => "getMut",
                };
                self.runtime_call(Called::Method(member), Panics::Never, arguments, span, out)
            }
            IoFunction::TakeGetMut => {
                let member = match lent_held(arguments, StdType::IoTake, 0) {
                    Lent::Object => "getRef",
                    Lent::Place => "getMut",
                };
                self.runtime_call(Called::Method(member), Panics::Never, arguments, span, out)
            }
            IoFunction::ChainGetMut => {
                let member = match (
                    lent_held(arguments, StdType::IoChain, 0),
                    lent_held(arguments, StdType::IoChain, 1),
                ) {
                    (Lent::Object, Lent::Object) => "getRef",
                    (Lent::Object, Lent::Place) => "getMutHeldFirst",
                    (Lent::Place, Lent::Object) => "getMutHeldSecond",
                    (Lent::Place, Lent::Place) => "getMut",
                };
                self.runtime_call(Called::Method(member), Panics::Never, arguments, span, out)
            }
            // A `Take`'s limit is the field it keeps.
            IoFunction::TakeLimit => Some(self.one(arguments, span, out)?.member("limit")),
            IoFunction::TakeSetLimit => self.runtime_call(
                Called::Method("setLimit"),
                Panics::Never,
                arguments,
                span,
                out,
            ),
            IoFunction::Empty => Some(reading(Reading::IoEmpty).call(Vec::new())),
            IoFunction::Sink => Some(reading(Reading::IoSink).call(Vec::new())),
            IoFunction::Repeat => self.constructed(reading(Reading::IoRepeat), arguments, out),
            // `by_ref` is the `&mut` it is called on.
            IoFunction::ByRef => self.one(arguments, span, out),
            IoFunction::Copy => self.io_copy(call, arguments, span, out),
            IoFunction::ReadToString => {
                let reader = self.one(arguments, span, out)?;
                Some(
                    reading(Reading::IoReads)
                        .member("readToString")
                        .call(vec![
                            reader,
                            self.io_witness(call, StdTrait::IoRead, COPY_IMPL, span)?,
                        ])
                        .tried(),
                )
            }
            IoFunction::Buffered(buffered) => {
                self.buffered_call(buffered, call, arguments, span, out)
            }
            IoFunction::Borrowed(function) => {
                self.borrowed_buf_call(function, call, arguments, span, out)
            }
            IoFunction::Slices(slices) => {
                let member = match slices {
                    IoSliceFunction::New
                    | IoSliceFunction::MutNew
                    | IoSliceFunction::AsSlice
                    | IoSliceFunction::MutIntoSlice => return self.one(arguments, span, out),
                    IoSliceFunction::Advance => "advance",
                    IoSliceFunction::MutAdvance => "advanceMut",
                    IoSliceFunction::AdvanceSlices => "advanceSlices",
                    IoSliceFunction::MutAdvanceSlices => "advanceSlicesMut",
                };
                self.runtime_call(
                    Called::Made(Runtime::Reading(Reading::IoSlices), member),
                    Panics::May,
                    arguments,
                    span,
                    out,
                )
            }
        }
    }

    /// `io::Error::new` with its kind, or `io::Error::other`: the error it holds boxed.
    fn io_error_made(
        &mut self,
        member: &str,
        kinded: bool,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(arguments.iter(), out)?;
        let (kind, error, source) = match (kinded, values.as_slice(), arguments) {
            (true, [kind, error], [_, source]) => (Some(kind.clone()), error.clone(), &source.ty),
            (false, [error], [source]) => (None, error.clone(), &source.ty),
            (true | false, _, _) => {
                self.module
                    .error(span, "rydshift: io::Error constructor without its error");
                return None;
            }
        };
        let boxed = self.boxed_error(error, source, &call.proofs, span, out)?;
        let made = kind.into_iter().chain(std::iter::once(boxed)).collect();
        Some(Runtime::IoError.value().member(member).call(made))
    }

    /// `made`, a type of the runtime's, constructed of every operand.
    fn constructed(
        &mut self,
        made: SwiftExpression,
        arguments: &'ir [Expression],
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        Some(made.call(self.operands(arguments.iter(), out)?))
    }

    /// A handle of a standard stream, its lock, or a write to it: the runtime's, handed what
    /// stands for the writer, which is evaluated and names the stream alone.
    fn stream_call(
        &mut self,
        member: &str,
        panics: Panics,
        arguments: &'ir [Expression],
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let call = Runtime::Io
            .value()
            .member(member)
            .call(self.operands(arguments.iter(), out)?);
        Some(match panics {
            Panics::May => call.tried(),
            Panics::Never => call,
        })
    }

    /// The witness of the impl of `trait_id` among what `call` is handed, as a value, or the error
    /// `missing`.
    fn io_witness(
        &self,
        call: &Call,
        trait_id: StdTrait,
        missing: &str,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(proof) = call
            .proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(trait_id))
        else {
            self.module.error(span, missing);
            return None;
        };
        Some(SwiftExpression::Metatype(
            self.module.witness_type(proof, span)?,
        ))
    }

    /// `io::copy`, which takes a `&mut` of each, the object itself where it is one.
    fn io_copy(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(arguments.iter(), out)?;
        let ([reader, writer], [reader_operand, writer_operand]) = (values.as_slice(), arguments)
        else {
            self.module
                .error(span, "rydshift: `io::copy` without its reader and writer");
            return None;
        };
        let place = |value: &SwiftExpression, operand: &Expression| {
            if let Type::Reference { pointee, .. } = &operand.ty
                && changed_in_place(pointee)
            {
                Runtime::MutRef
                    .value()
                    .member("of")
                    .call(vec![value.clone()])
            } else {
                value.clone()
            }
        };
        let (
            Type::Reference {
                pointee: read_type, ..
            },
            Type::Reference {
                pointee: write_type,
                ..
            },
        ) = (&reader_operand.ty, &writer_operand.ty)
        else {
            self.module.error(
                span,
                "rydshift: `io::copy` of what is no `&mut` of a reader and a writer",
            );
            return None;
        };
        let reads = Runtime::Reading(Reading::IoReads).value();
        let read_witness =
            |lowering: &Self| lowering.io_witness(call, StdTrait::IoRead, COPY_IMPL, span);
        let write_witness =
            |lowering: &Self| lowering.io_witness(call, StdTrait::IoWrite, COPY_IMPL, span);
        // A reader held in memory copies itself; a `BufReader` decides as it copies, by the
        // writer's priority; any other reader is copied by the writer.
        let copied = match (CopyReader::of(read_type), CopyWriter::of(write_type)) {
            (CopyReader::Slice, _) => reads.member("copySlice").call(vec![
                if self.module.held_reference(read_type) {
                    Runtime::MutSlice
                        .value()
                        .member("reslicing")
                        .call(vec![place(reader, reader_operand)])
                } else {
                    place(reader, reader_operand)
                },
                place(writer, writer_operand),
                write_witness(self)?,
            ]),
            (CopyReader::Deque, _) => reads.member("copyDeque").call(vec![
                reader.clone(),
                place(writer, writer_operand),
                write_witness(self)?,
            ]),
            (CopyReader::Buffered, copying) => {
                let Some(inner) = call
                    .proofs
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IoRead))
                    .and_then(|proof| {
                        proof.nested.iter().find(|nested| {
                            nested.trait_ref.trait_id == TraitId::Std(StdTrait::IoRead)
                        })
                    })
                else {
                    self.module.error(
                        span,
                        "rydshift: `io::copy` from a `BufReader` without its reader's `Read`",
                    );
                    return None;
                };
                let inner = SwiftExpression::Metatype(self.module.witness_type(inner, span)?);
                let spec = match copying {
                    CopyWriter::Unbuffered => {
                        let SwiftExpression::Metatype(writing) = write_witness(self)? else {
                            self.module.error(span, COPY_IMPL);
                            return None;
                        };
                        Runtime::Reading(Reading::UnbufferedCopy).ty(vec![writing])
                    }
                    CopyWriter::Vec => Runtime::Reading(Reading::VecCopy).ty(Vec::new()),
                    CopyWriter::Buffered => {
                        let Type::Std(StdType::BufWriter, held) = &**write_type else {
                            self.module.error(span, COPY_IMPL);
                            return None;
                        };
                        let written = held.first().and_then(|held| self.ty(held, span))?;
                        Runtime::Reading(Reading::BufWriterCopy).ty(vec![written])
                    }
                };
                reads.member("copyFromBufReader").call(vec![
                    place(reader, reader_operand),
                    inner,
                    place(writer, writer_operand),
                    SwiftExpression::Metatype(spec),
                ])
            }
            (CopyReader::Unbuffered, CopyWriter::Unbuffered) => reads.member("copy").call(vec![
                place(reader, reader_operand),
                read_witness(self)?,
                place(writer, writer_operand),
                write_witness(self)?,
            ]),
            // A `&mut` of a vector or of a `BufWriter` is the object.
            (CopyReader::Unbuffered, CopyWriter::Vec) => reads.member("copyToVec").call(vec![
                place(reader, reader_operand),
                read_witness(self)?,
                writer.clone(),
            ]),
            (CopyReader::Unbuffered, CopyWriter::Buffered) => {
                reads.member("copyToBufWriter").call(vec![
                    place(reader, reader_operand),
                    read_witness(self)?,
                    writer.clone(),
                ])
            }
        };
        Some(copied.tried())
    }
}

/// The runtime's write of `method` to `stream`, and whether it may panic.
const fn stream_write(stream: IoStream, method: IoWriteMethod) -> (&'static str, Panics) {
    match (stream, method) {
        (IoStream::Out, IoWriteMethod::Write) => ("stdoutWrite", Panics::May),
        (IoStream::Err, IoWriteMethod::Write) => ("stderrWrite", Panics::Never),
        (IoStream::Out, IoWriteMethod::WriteFmt) => ("stdoutWriteFmt", Panics::May),
        (IoStream::Err, IoWriteMethod::WriteFmt) => ("stderrWriteFmt", Panics::May),
        (IoStream::Out, IoWriteMethod::WriteAll) => ("stdoutWriteAll", Panics::May),
        (IoStream::Err, IoWriteMethod::WriteAll) => ("stderrWriteAll", Panics::Never),
        // Standard output's flush writes through its line writer, which may panic.
        (IoStream::Out, IoWriteMethod::Flush) => ("stdoutFlush", Panics::May),
        (IoStream::Err, IoWriteMethod::Flush) => ("stderrFlush", Panics::Never),
        (IoStream::Out, IoWriteMethod::WriteVectored) => ("stdoutWriteVectored", Panics::May),
        (IoStream::Err, IoWriteMethod::WriteVectored) => ("stderrWriteVectored", Panics::Never),
        (IoStream::Out | IoStream::Err, IoWriteMethod::IsWriteVectored) => {
            ("streamIsWriteVectored", Panics::Never)
        }
        (IoStream::Out, IoWriteMethod::WriteAllVectored) => ("stdoutWriteAllVectored", Panics::May),
        (IoStream::Err, IoWriteMethod::WriteAllVectored) => ("stderrWriteAllVectored", Panics::May),
    }
}

/// What a `&mut` is of what the receiver, a `held_by` behind references, holds at `index` among
/// its type's arguments.
fn lent_held(arguments: &[Expression], held_by: StdType, index: usize) -> Lent {
    let held = arguments.first().and_then(|receiver| {
        if let Type::Std(std_type, held) = receiver.ty.peel_references()
            && *std_type == held_by
        {
            held.get(index)
        } else {
            None
        }
    });
    if held.is_some_and(mutable_reference_is_object) {
        Lent::Object
    } else {
        Lent::Place
    }
}
