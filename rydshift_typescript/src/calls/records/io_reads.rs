//! The records of `io::Read`, `io::BufRead` and `io::Seek`: the runtime's for a byte slice, a
//! cursor of the `AsRef<[u8]>` of what it holds, `io::empty` and `io::repeat`, `Take` and `Chain` of the records of what they read, and
//! a box's or a `&mut`'s the record of what it reaches.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::DynField;
use super::super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::held::Counting;

/// A trait of reading.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    Read,
    BufRead,
    Seek,
}

impl Reading {
    fn of(trait_id: StdTrait) -> Option<Self> {
        if trait_id == StdTrait::IoRead {
            Some(Self::Read)
        } else if trait_id == StdTrait::BufRead {
            Some(Self::BufRead)
        } else if trait_id == StdTrait::Seek {
            Some(Self::Seek)
        } else {
            None
        }
    }
}

/// A reader of the standard library whose records the runtime holds.
#[derive(Clone, Copy)]
enum RuntimeReader {
    Slice,
    Deque,
    Empty,
    Repeat,
    /// A handle of standard input, or a shared one.
    Stdin,
    StdinLock,
    /// A file, or a shared one.
    File,
    /// A child's standard output or error, or a pipe's end, which cannot seek.
    Pipe,
}

impl RuntimeReader {
    fn of(ty: &Type) -> Option<Self> {
        match ty {
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(&**pointee, Type::Slice(element) if **element == Type::Int(IntType::U8)) => {
                Some(Self::Slice)
            }
            Type::Std(StdType::VecDeque, elements)
                if elements.first() == Some(&Type::Int(IntType::U8)) =>
            {
                Some(Self::Deque)
            }
            Type::Std(StdType::IoEmpty, _) => Some(Self::Empty),
            Type::Std(StdType::IoRepeat, _) => Some(Self::Repeat),
            Type::Std(StdType::Stdin, _) => Some(Self::Stdin),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::Stdin, _)) => Some(Self::Stdin),
            Type::Std(StdType::StdinLock, _) => Some(Self::StdinLock),
            Type::Std(StdType::Fs(FsType::File), _) => Some(Self::File),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::Fs(FsType::File), _)) => Some(Self::File),
            Type::Std(
                StdType::Process(
                    ProcessType::ChildStdout | ProcessType::ChildStderr | ProcessType::PipeReader,
                ),
                _,
            ) => Some(Self::Pipe),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(
                **pointee,
                Type::Std(StdType::Process(ProcessType::PipeReader), _)
            ) =>
            {
                Some(Self::Pipe)
            }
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

    /// The namespace that holds this reader's records.
    const fn namespace(self) -> RuntimeValue {
        match self {
            Self::File | Self::Pipe => RuntimeValue::FsFile,
            Self::Slice
            | Self::Deque
            | Self::Empty
            | Self::Repeat
            | Self::Stdin
            | Self::StdinLock => RuntimeValue::Io,
        }
    }

    /// The runtime's record of `reading` of this reader, where it has the impl.
    const fn record(self, reading: Reading) -> Option<&'static str> {
        match (self, reading) {
            (Self::Slice, Reading::Read) => Some("SliceRead"),
            (Self::Slice, Reading::BufRead) => Some("SliceBufRead"),
            (Self::Deque, Reading::Read) => Some("DequeRead"),
            (Self::Deque, Reading::BufRead) => Some("DequeBufRead"),
            (Self::Empty, Reading::Read) => Some("EmptyRead"),
            (Self::Empty, Reading::BufRead) => Some("EmptyBufRead"),
            (Self::Empty, Reading::Seek) => Some("EmptySeek"),
            (Self::Repeat, Reading::Read) => Some("RepeatRead"),
            (Self::Stdin | Self::StdinLock, Reading::Read) => Some("StdinRead"),
            (Self::StdinLock, Reading::BufRead) => Some("StdinBufRead"),
            (Self::File | Self::Pipe, Reading::Read) => Some("IoRead"),
            (Self::File, Reading::Seek) => Some("Seek"),
            (
                Self::Slice
                | Self::Deque
                | Self::Repeat
                | Self::Stdin
                | Self::StdinLock
                | Self::Pipe,
                Reading::Seek,
            )
            | (Self::Repeat | Self::Stdin | Self::File | Self::Pipe, Reading::BufRead) => None,
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `io::Read`, `io::BufRead` or `io::Seek` that `bound`, a proof of the
    /// standard library's, selects, as the program calls it.
    pub(crate) fn io_read_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        // A box, and a `&mut`, read as what they reach.
        if let Type::Std(StdType::Box, _) | Type::Reference { mutable: true, .. } =
            &bound.trait_ref.self_ty
            && let Some(held) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == bound.trait_ref.trait_id)
        {
            return self.trait_record(held, span);
        }
        let counting = Counting::of(bound.trait_ref.trait_id)?;
        let record = self.runtime_io_read_record(bound, span)?;
        let held = self.held_record(counting, record);
        // A bound by `BufRead` reaches `Read`, its supertrait, through the record it holds.
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::BufRead)
            && let Some(read) = bound
                .supertraits
                .iter()
                .find(|supertrait| supertrait.trait_ref.trait_id == TraitId::Std(StdTrait::IoRead))
        {
            let read = self.trait_record(read, span)?;
            return Some(self.js.object_with_spread(
                held,
                [(TraitRecordMember::IoRead.as_str().to_owned(), read)],
            ));
        }
        Some(held)
    }

    /// The runtime's own record of `io::Read`, `io::BufRead` or `io::Seek` that `bound`, a proof
    /// of the standard library's, selects, the records it is made of as the runtime takes them.
    pub(crate) fn runtime_io_read_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let Some(reading) = (match bound.trait_ref.trait_id {
            TraitId::Std(trait_id) => Reading::of(trait_id),
            TraitId::User(_) => None,
        }) else {
            self.error(span, "rydshift: a record of reading of no trait of reading");
            return None;
        };
        let nested = |index: usize| -> Option<JsExpression<'a>> {
            let Some(proof) = bound
                .nested
                .iter()
                .filter(|nested| nested.trait_ref.trait_id == bound.trait_ref.trait_id)
                .nth(index)
            else {
                self.error(
                    span,
                    "rydshift: a record of reading without the record of what it reads",
                );
                return None;
            };
            self.runtime_record(proof, span)
        };
        match &bound.trait_ref.self_ty {
            // A box, and a `&mut`, read as what they reach.
            self_ty @ (Type::Std(StdType::Box, _) | Type::Reference { mutable: true, .. }) => {
                Some(self.runtime_record_of_borrow(self_ty, bound.trait_ref.trait_id, nested(0)?))
            }
            // A cursor reads what it holds by its `AsRef<[u8]>`, which its impl is bound by.
            Type::Std(StdType::Cursor, _) => {
                let Some(viewing) = bound.nested.iter().find(|nested| {
                    nested.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
                }) else {
                    self.error(
                        span,
                        "rydshift: a cursor's impl of reading without its `AsRef<[u8]>`",
                    );
                    return None;
                };
                let made = match reading {
                    Reading::Read => "cursorRead",
                    Reading::BufRead => "cursorBufRead",
                    Reading::Seek => "cursorSeek",
                };
                let view = self.trait_record(viewing, span)?;
                Some(
                    self.js
                        .call(self.runtime_member(RuntimeValue::Io, made), [view]),
                )
            }
            // An adapter hands each record what it holds as that record reads it.
            Type::Std(StdType::IoTake, held) => {
                let made = match reading {
                    Reading::Read => "takeRead",
                    Reading::BufRead => "takeBufRead",
                    Reading::Seek => "takeSeek",
                };
                Some(self.js.call(
                    self.runtime_member(RuntimeValue::Io, made),
                    [nested(0)?, self.reach(held.first()?)],
                ))
            }
            // A buffered reader reads by what it wraps reads, and seeks by its seeking; a
            // buffered writer seeks by its writer's.
            Type::Std(standard @ (StdType::BufReader | StdType::BufWriter), held) => {
                let (namespace, inner) = if *standard == StdType::BufReader {
                    (
                        RuntimeValue::BufReader,
                        if reading == Reading::Seek {
                            StdTrait::Seek
                        } else {
                            StdTrait::IoRead
                        },
                    )
                } else {
                    (RuntimeValue::BufWriter, StdTrait::Seek)
                };
                let member = match reading {
                    Reading::Read => "Read",
                    Reading::BufRead => "BufRead",
                    Reading::Seek => "Seek",
                };
                let Some(proof) = bound
                    .nested
                    .iter()
                    .find(|nested| nested.trait_ref.trait_id == TraitId::Std(inner))
                else {
                    self.error(
                        span,
                        "rydshift: a buffered reader's record without what it wraps",
                    );
                    return None;
                };
                Some(self.js.call(
                    self.runtime_member(namespace, member),
                    [self.runtime_record(proof, span)?, self.reach(held.first()?)],
                ))
            }
            Type::Std(StdType::IoChain, held) if reading != Reading::Seek => {
                let made = if reading == Reading::Read {
                    "chainRead"
                } else {
                    "chainBufRead"
                };
                Some(self.js.call(
                    self.runtime_member(RuntimeValue::Io, made),
                    [
                        nested(0)?,
                        nested(1)?,
                        self.reach(held.first()?),
                        self.reach(held.get(1)?),
                    ],
                ))
            }
            self_ty => {
                let Some(record) = RuntimeReader::of(self_ty).and_then(|reader| {
                    reader
                        .record(reading)
                        .map(|member| self.runtime_member(reader.namespace(), member))
                }) else {
                    self.error(
                        span,
                        "rydshift: a resolved standard impl of reading has no runtime record",
                    );
                    return None;
                };
                Some(record)
            }
        }
    }

    /// How an adapter or an iterator of a reader hands a record what it holds, of `ty`: the
    /// value itself, where a `&mut` of it is the value, an object, or where it is a borrow held as
    /// the object it refers to, whose record takes that; the place of its field otherwise.
    pub(crate) fn reach(&self, ty: &Type) -> JsExpression<'a> {
        let placed = if let Type::Reference {
            mutable: true,
            pointee,
        } = ty
        {
            self.lent_by_place(true, pointee)
        } else {
            self.reference_is_boxed(ty)
        };
        let reach = if placed { "placedReach" } else { "heldReach" };
        self.runtime_member(RuntimeValue::Io, reach)
    }

    /// The record of a trait of reading of a trait object: each method the object's own, through
    /// the record its vtable holds by name, handed the object's data.
    pub(super) fn io_read_vtable_record(&self, bound: &Proof) -> Option<JsExpression<'a>> {
        let read: &[(TraitMethod, &[&str])] = &[
            (TraitMethod::Read, &["buf"]),
            (TraitMethod::ReadExact, &["buf"]),
            (TraitMethod::ReadToEnd, &["buf"]),
            (TraitMethod::ReadToString, &["buf"]),
            (TraitMethod::ReadVectored, &["buffers"]),
            (TraitMethod::IsReadVectored, &[]),
        ];
        let buf_read: &[(TraitMethod, &[&str])] = &[
            (TraitMethod::FillBuf, &[]),
            (TraitMethod::Consume, &["amount"]),
            (TraitMethod::ReadUntil, &["byte", "buf"]),
            (TraitMethod::SkipUntil, &["byte"]),
            (TraitMethod::ReadLine, &["buf"]),
        ];
        let seek: &[(TraitMethod, &[&str])] = &[
            (TraitMethod::Seek, &["from"]),
            (TraitMethod::Rewind, &[]),
            (TraitMethod::StreamPosition, &[]),
            (TraitMethod::SeekRelative, &["offset"]),
        ];
        let trait_id = bound.trait_ref.trait_id;
        let (held, members) = if trait_id == TraitId::Std(StdTrait::IoRead) {
            (TraitRecordMember::IoRead, read)
        } else if trait_id == TraitId::Std(StdTrait::BufRead) {
            (TraitRecordMember::BufRead, buf_read)
        } else if trait_id == TraitId::Std(StdTrait::Seek) {
            (TraitRecordMember::Seek, seek)
        } else {
            return None;
        };
        let js = &self.js;
        let reader = "reader";
        let mut properties: Vec<(String, JsExpression<'a>)> = members
            .iter()
            .map(|(method, operands)| {
                let record = js.member(
                    js.member(self.lent_object(reader), DynField::Vtable.as_str()),
                    held.as_str(),
                );
                let params = std::iter::once(JsParam {
                    name: reader.to_string(),
                    ty: Some(self.lent_object_type(&bound.trait_ref.self_ty)),
                    optional: false,
                })
                .chain(operands.iter().map(|name| JsParam {
                    name: (*name).to_string(),
                    ty: None,
                    optional: false,
                }))
                .collect();
                // Each method takes the reader by `&mut`, and is handed a place of it.
                let values = std::iter::once(self.object_place(self.lent_object(reader)))
                    .chain(operands.iter().map(|name| js.ident(name)));
                (
                    method.as_str().to_string(),
                    js.arrow_expr(params, js.call(js.member(record, method.as_str()), values)),
                )
            })
            .collect();
        // `read_buf`, which only the runtime calls, the object's own.
        if held == TraitRecordMember::IoRead {
            let record = js.member(
                js.member(self.lent_object(reader), DynField::Vtable.as_str()),
                held.as_str(),
            );
            let params = std::iter::once(JsParam {
                name: reader.to_string(),
                ty: Some(self.lent_object_type(&bound.trait_ref.self_ty)),
                optional: false,
            })
            .chain(["buf", "cursor"].into_iter().map(|name| JsParam {
                name: name.to_string(),
                ty: None,
                optional: false,
            }))
            .collect();
            let values = [
                self.object_place(self.lent_object(reader)),
                js.ident("buf"),
                js.ident("cursor"),
            ];
            properties.push((
                TraitMethod::ReadBuf.as_str().to_string(),
                js.arrow_expr(
                    params,
                    js.call(js.member(record, TraitMethod::ReadBuf.as_str()), values),
                ),
            ));
        }
        // A buffered reader's record holds that of `Read`, its supertrait, the object's too.
        if held == TraitRecordMember::BufRead {
            let mut read = bound.clone();
            read.trait_ref.trait_id = TraitId::Std(StdTrait::IoRead);
            properties.push((
                TraitRecordMember::IoRead.as_str().to_string(),
                self.io_read_vtable_record(&read)?,
            ));
        }
        // Its type gives each operand its own.
        Some(JsExpression::new_ts_satisfies_expression(
            SPAN,
            js.object(properties),
            self.std_dictionary_type(&bound.trait_ref),
            js,
        ))
    }
}
