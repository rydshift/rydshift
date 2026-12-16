//! A call of a method of `io::Read` or `io::BufRead`: what a record has, through the record of the
//! reader's impl as a write goes through its writer's, and the adapters the runtime makes of the
//! reader and that record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::io::{BufReadMethod, IoReadMethod};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitMethod;
use super::writes::Receiver;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn io_read_call(
        &self,
        method: IoReadMethod,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(member) = TraitMethod::of_io_read(method) {
            return self.write_call(StdTrait::IoRead, member, proof, arguments, span);
        }
        let mut values = self.operands(arguments).into_iter();
        let Some(reader) = values.next() else {
            return self.rejected(span, "rydshift: a read without its reader");
        };
        let io = |member: &str, handed: Vec<JsExpression<'a>>| {
            self.js
                .call(self.runtime_member(RuntimeValue::Io, member), handed)
        };
        match method {
            IoReadMethod::Bytes => {
                let Some(record) = self.runtime_record(proof, span) else {
                    return self.js.undefined();
                };
                // `Bytes::size_hint` is the reader's `SizeHint`, which its type decides.
                let Some(held) = arguments.first() else {
                    return self.rejected(span, "rydshift: a read without its reader");
                };
                let hint = self.reader_hint(&held.ty);
                io(
                    "bytes",
                    vec![reader, record, self.reach(&held.ty)]
                        .into_iter()
                        .chain(self.trailing_optional(vec![hint, self.reader_drop(arguments)]))
                        .collect(),
                )
            }
            IoReadMethod::Take => io("take", std::iter::once(reader).chain(values).collect()),
            // A read into a cursor reads through the record's own `read_buf`.
            IoReadMethod::ReadBuf | IoReadMethod::ReadBufExact => {
                let (reader, held) =
                    self.held_through(StdTrait::IoRead, proof, reader, Receiver::Mutable);
                let Some(record) = self.called_record(held, span) else {
                    return self.js.undefined();
                };
                let member = if method == IoReadMethod::ReadBuf {
                    "readBuf"
                } else {
                    "readBufExact"
                };
                io(
                    member,
                    std::iter::once(reader)
                        .chain([record])
                        .chain(values)
                        .collect(),
                )
            }
            IoReadMethod::Chain => io("chain", std::iter::once(reader).chain(values).collect()),
            IoReadMethod::Read
            | IoReadMethod::ReadExact
            | IoReadMethod::ReadToEnd
            | IoReadMethod::ReadToString
            | IoReadMethod::ReadVectored
            | IoReadMethod::IsReadVectored => {
                self.rejected(span, "rydshift: a read a record holds reached the adapters")
            }
        }
    }

    pub(super) fn buf_read_call(
        &self,
        method: BufReadMethod,
        proof: &Proof,
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(member) = TraitMethod::of_buf_read(method) {
            return self.write_call(StdTrait::BufRead, member, proof, arguments, span);
        }
        let mut values = self.operands(arguments).into_iter();
        let Some(reader) = values.next() else {
            return self.rejected(span, "rydshift: a read without its reader");
        };
        let Some(record) = self.runtime_record(proof, span) else {
            return self.js.undefined();
        };
        let Some(reach) = arguments.first().map(|held| self.reach(&held.ty)) else {
            return self.rejected(span, "rydshift: a read without its reader");
        };
        let io = |member: &str, handed: Vec<JsExpression<'a>>| {
            self.js
                .call(self.runtime_member(RuntimeValue::Io, member), handed)
        };
        match method {
            // A line is a string, held as the program holds one.
            BufReadMethod::Lines => io(
                "lines",
                vec![reader, record, reach, self.text_holding()]
                    .into_iter()
                    .chain(self.reader_drop(arguments))
                    .collect(),
            ),
            BufReadMethod::Split => io(
                "split",
                std::iter::once(reader)
                    .chain([record, reach])
                    .chain(values)
                    .chain(self.reader_drop(arguments))
                    .collect(),
            ),
            BufReadMethod::FillBuf
            | BufReadMethod::Consume
            | BufReadMethod::ReadUntil
            | BufReadMethod::SkipUntil
            | BufReadMethod::ReadLine => {
                self.rejected(span, "rydshift: a read a record holds reached the adapters")
            }
        }
    }

    /// The drop of the reader an iterator of it holds, which drops it as its field, where the
    /// reader has glue.
    fn reader_drop(&self, arguments: &[&Expression]) -> Option<JsExpression<'a>> {
        self.drop_function(&arguments.first()?.ty)
    }

    /// The `SizeHint` of a reader of `ty`, which Rust specializes by the type: a byte slice's, an
    /// `io::empty`'s, an `io::repeat`'s, a `Take`'s, a `Chain`'s and a `BufReader`'s of what they read, a `&mut`'s
    /// and a box's of what they reach. `None` for any other, which hints nothing.
    pub(crate) fn reader_hint(&self, ty: &Type) -> Option<JsExpression<'a>> {
        let io = |member: &str| self.runtime_member(RuntimeValue::Io, member);
        match ty {
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(&**pointee, Type::Slice(element) if **element == Type::Int(IntType::U8)) => {
                Some(io("sliceHint"))
            }
            // A `&mut` held as a place reads what the place holds; one of an object is the object.
            Type::Reference {
                mutable: true,
                pointee,
            } if self.reference_is_boxed(pointee) => {
                Some(self.js.call(io("placeHint"), [self.reader_hint(pointee)?]))
            }
            Type::Reference {
                mutable: true,
                pointee,
            } => self.reader_hint(pointee),
            Type::Std(StdType::IoEmpty, _) => Some(io("emptyHint")),
            Type::Std(StdType::IoRepeat, _) => Some(io("repeatHint")),
            // Its limit bounds it, whatever it reads.
            Type::Std(StdType::IoTake, arguments) => Some(
                self.js.call(
                    io("takeHint"),
                    [self
                        .reader_hint(arguments.first()?)
                        .unwrap_or_else(|| self.no_hint())],
                ),
            ),
            Type::Std(StdType::IoChain, arguments) => {
                let (first, second) = (arguments.first()?, arguments.get(1)?);
                if self.reader_hint(first).is_none() && self.reader_hint(second).is_none() {
                    return None;
                }
                Some(self.js.call(
                    io("chainHint"),
                    [
                        self.reader_hint(first).unwrap_or_else(|| self.no_hint()),
                        self.reader_hint(second).unwrap_or_else(|| self.no_hint()),
                    ],
                ))
            }
            // What is read ahead counts with what it reads, which hints whatever it is.
            Type::Std(StdType::BufReader, arguments) => Some(
                self.js.call(
                    io("bufReaderHint"),
                    [self
                        .reader_hint(arguments.first()?)
                        .unwrap_or_else(|| self.no_hint())],
                ),
            ),
            // A box is the value it holds.
            Type::Std(StdType::Box, arguments) => self.reader_hint(arguments.first()?),
            Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        }
    }

    /// The hint of a reader whose type has none: nothing known.
    fn no_hint(&self) -> JsExpression<'a> {
        self.js.arrow_expr(
            Vec::new(),
            self.js.array([self.js.number(0.0), self.js.null()]),
        )
    }
}
