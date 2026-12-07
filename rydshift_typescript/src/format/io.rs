//! Calls that construct and inspect `io::Error`, and that write to a standard stream.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::io::{CopyReader, CopyWriter, IoFunction, IoStream};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn io_call(
        &self,
        function: IoFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let io = |member: &str, handed: Vec<JsExpression<'a>>| {
            self.js
                .call(self.runtime_member(RuntimeValue::Io, member), handed)
        };
        let record_of = |trait_id: StdTrait| {
            impls
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(trait_id))
                .and_then(|proof| self.runtime_record(proof, span))
        };
        // Whether the `&mut` of what a cursor or an adapter holds at `index` among its type's
        // arguments is a place, as it is of what is no object.
        let place_held = |held_by: StdType, index: usize| {
            arguments
                .first()
                .and_then(|receiver| {
                    if let Type::Std(std_type, held) = receiver.ty.peel_references()
                        && *std_type == held_by
                    {
                        held.get(index)
                    } else {
                        None
                    }
                })
                .is_some_and(|held| self.reference_is_boxed(held))
        };
        let method = match function {
            IoFunction::Buffered(buffered) => {
                return self.buffered_call(buffered, impls, arguments, values, span);
            }
            IoFunction::Slices(slices) => return self.io_slice_call(slices, values, span),
            IoFunction::Borrowed(borrowed) => {
                return self.borrowed_buf_call(borrowed, arguments, values, span);
            }
            IoFunction::CursorNew => "cursorNew",
            IoFunction::CursorPosition => "cursorPosition",
            IoFunction::CursorSetPosition => "cursorSetPosition",
            IoFunction::CursorGetRef => "cursorGetRef",
            // A `&mut` of what is no object is the place of what the cursor or the adapter holds.
            IoFunction::CursorGetMut if place_held(StdType::Cursor, 0) => "cursorGetMutRef",
            IoFunction::CursorGetMut => "cursorGetRef",
            IoFunction::TakeGetMut if place_held(StdType::IoTake, 0) => "takeGetMutRef",
            IoFunction::TakeGetRef | IoFunction::TakeIntoInner | IoFunction::TakeGetMut => {
                "takeGetRef"
            }
            IoFunction::TakeLimit => "takeLimit",
            IoFunction::TakePosition => "takePosition",
            IoFunction::TakeSetLimit => "takeSetLimit",
            IoFunction::ChainGetRef | IoFunction::ChainIntoInner => "chainGetRef",
            IoFunction::ChainGetMut => {
                let places = [
                    self.js.bool(place_held(StdType::IoChain, 0)),
                    self.js.bool(place_held(StdType::IoChain, 1)),
                ];
                return io("chainGetMut", values.chain(places).collect());
            }
            // `by_ref` is the `&mut` it is called on.
            IoFunction::ByRef => {
                return values.next().unwrap_or_else(|| {
                    self.rejected(span, "rydshift: `by_ref` without its receiver")
                });
            }
            IoFunction::CursorIntoInner => "cursorIntoInner",
            IoFunction::Empty => "empty",
            IoFunction::Repeat => "repeat",
            IoFunction::Sink => "sink",
            IoFunction::Copy => {
                let (Some(read), Some(write)) =
                    (record_of(StdTrait::IoRead), record_of(StdTrait::IoWrite))
                else {
                    return self.rejected(
                        span,
                        "rydshift: `io::copy` without its reader's and writer's impls",
                    );
                };
                let (Some(reader), Some(writer)) = (values.next(), values.next()) else {
                    return self
                        .rejected(span, "rydshift: `io::copy` without its reader and writer");
                };
                let (
                    Some(Type::Reference {
                        pointee: read_type, ..
                    }),
                    Some(Type::Reference {
                        pointee: write_type,
                        ..
                    }),
                ) = (
                    arguments.first().map(|reader| &reader.ty),
                    arguments.get(1).map(|writer| &writer.ty),
                )
                else {
                    return self.rejected(
                        span,
                        "rydshift: `io::copy` of what is no `&mut` of a reader and a writer",
                    );
                };
                // A reader held in memory copies itself; a `BufReader` decides as it copies, by
                // the writer's priority; any other reader is copied by the writer.
                return match (CopyReader::of(read_type), CopyWriter::of(write_type)) {
                    (CopyReader::Slice, _) => io("copySlice", vec![reader, writer, write]),
                    (CopyReader::Deque, _) => io("copyDeque", vec![reader, writer, write]),
                    (CopyReader::Buffered, copied) => {
                        let spec = match copied {
                            CopyWriter::Unbuffered => "UNBUFFERED_COPY",
                            CopyWriter::Vec => "VEC_COPY",
                            CopyWriter::Buffered => "BUF_WRITER_COPY",
                        };
                        io(
                            "copyFromBufReader",
                            vec![
                                reader,
                                read,
                                writer,
                                write,
                                self.runtime_member(RuntimeValue::Io, spec),
                            ],
                        )
                    }
                    (CopyReader::Unbuffered, CopyWriter::Unbuffered) => {
                        io("copy", vec![reader, read, writer, write])
                    }
                    (CopyReader::Unbuffered, CopyWriter::Vec) => {
                        io("copyToVec", vec![reader, read, writer])
                    }
                    (CopyReader::Unbuffered, CopyWriter::Buffered) => {
                        io("copyToBufWriter", vec![reader, read, writer])
                    }
                };
            }
            IoFunction::ReadToString => {
                let Some(read) = record_of(StdTrait::IoRead) else {
                    return self.rejected(
                        span,
                        "rydshift: `io::read_to_string` without its reader's impl",
                    );
                };
                let Some(reader) = values.next() else {
                    return self
                        .rejected(span, "rydshift: `io::read_to_string` without its reader");
                };
                let Some(held) = arguments.first() else {
                    return self
                        .rejected(span, "rydshift: `io::read_to_string` without its reader");
                };
                return io(
                    "readToString",
                    vec![reader, read, self.reach(&held.ty), self.text_holding()],
                );
            }
            IoFunction::New => "newError",
            IoFunction::Other => "other",
            IoFunction::Kind => "kind",
            IoFunction::RawOsError => "rawOsError",
            IoFunction::FromRawOsError => "fromRawOsError",
            IoFunction::LastOsError => "lastOsError",
            IoFunction::GetRef => "getRef",
            IoFunction::GetMut => "getMut",
            IoFunction::IntoInner => "intoInner",
            // A handle of a stream, and its lock, are nothing of their own: what makes one is
            // still evaluated.
            IoFunction::Stream(_) | IoFunction::Stdin => return self.js.undefined(),
            IoFunction::StdinReadLine => "stdinReadLine",
            // A line is a string, held as the program holds one.
            IoFunction::StdinLines => {
                return io(
                    "stdinLines",
                    values.chain(std::iter::once(self.text_holding())).collect(),
                );
            }
            IoFunction::Lock(_) | IoFunction::StdinLock => {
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
            // Every write to a stream is its record's: standard output's line writer, standard
            // error's raw stream.
            IoFunction::Write(stream, written) => {
                let record = match stream {
                    IoStream::Out => "StdoutWrite",
                    IoStream::Err => "StderrWrite",
                };
                let member = TraitMethod::of_io_written(written).as_str();
                return self.js.call(
                    self.js
                        .member(self.runtime_member(RuntimeValue::Io, record), member),
                    values,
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
