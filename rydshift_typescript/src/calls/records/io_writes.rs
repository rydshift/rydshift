//! The records of `io::Write`: the runtime's for a vector of bytes, a mutable slice of them, the
//! standard streams, a cursor, `io::sink` and `io::empty`, a box's the record of what it holds,
//! and a trait object's each method through its vtable.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::DynField;
use super::super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::super::super::runtime::types::RuntimeType;
use super::held::Counting;

/// A writer of the standard library whose record the runtime holds.
#[derive(Clone, Copy)]
enum RuntimeWriter {
    Vec,
    VecDeque,
    Slice,
    Stdout,
    Stderr,
    /// A cursor of a vector or of a `&mut` of one, which grows at its place.
    CursorVec,
    /// A cursor of a mutable slice, an array or a boxed slice, which never grows.
    CursorSlice,
    /// `io::Sink` and `io::Empty`, and shared references to them.
    Sink,
    /// A file, a child's standard input or a pipe's end, or a shared one.
    File,
}

/// Whether `ty` is `u8`.
fn byte(ty: &Type) -> bool {
    *ty == Type::Int(IntType::U8)
}

impl RuntimeWriter {
    fn of(ty: &Type) -> Option<Self> {
        match ty {
            Type::Std(StdType::Vec, arguments) if matches!(arguments.as_slice(), [element] if byte(element)) => {
                Some(Self::Vec)
            }
            Type::Std(StdType::VecDeque, arguments) if matches!(arguments.as_slice(), [element] if byte(element)) => {
                Some(Self::VecDeque)
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(&**pointee, Type::Slice(element) if byte(element)) => Some(Self::Slice),
            Type::Std(StdType::Cursor, held) => held.first().and_then(Self::cursor),
            Type::Std(StdType::IoSink | StdType::IoEmpty, _) => Some(Self::Sink),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::IoSink | StdType::IoEmpty, _)) => {
                Some(Self::Sink)
            }
            Type::Std(StdType::Fs(FsType::File), _) => Some(Self::File),
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::Fs(FsType::File), _)) => Some(Self::File),
            Type::Std(StdType::Process(ProcessType::ChildStdin | ProcessType::PipeWriter), _) => {
                Some(Self::File)
            }
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(
                **pointee,
                Type::Std(
                    StdType::Process(ProcessType::ChildStdin | ProcessType::PipeWriter),
                    _
                )
            ) =>
            {
                Some(Self::File)
            }
            Type::Std(StdType::Stdout | StdType::StdoutLock, _) => Some(Self::Stdout),
            Type::Std(StdType::Stderr | StdType::StderrLock, _) => Some(Self::Stderr),
            // `impl Write for &Stdout` and `&Stderr`: the stream's.
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::Stdout | StdType::Stderr, _)) => {
                Self::of(pointee)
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

    /// The writer of a cursor of `written`, where Rust has one.
    fn cursor(written: &Type) -> Option<Self> {
        match written {
            Type::Std(StdType::Vec, elements) if elements.first().is_some_and(byte) => {
                Some(Self::CursorVec)
            }
            Type::Reference {
                mutable: true,
                pointee,
            } => match &**pointee {
                Type::Std(StdType::Vec, elements) if elements.first().is_some_and(byte) => {
                    Some(Self::CursorVec)
                }
                Type::Slice(element) if byte(element) => Some(Self::CursorSlice),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            },
            Type::Array { element, .. } if byte(element) => Some(Self::CursorSlice),
            Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Slice(element)) if byte(element)) => {
                Some(Self::CursorSlice)
            }
            Type::Reference { mutable: false, .. }
            | Type::RawPointer { .. }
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
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        }
    }

    const fn record(self) -> &'static str {
        match self {
            Self::Vec => "VecWrite",
            Self::VecDeque => "VecDequeWrite",
            Self::Slice => "SliceWrite",
            Self::Stdout => "StdoutWrite",
            Self::Stderr => "StderrWrite",
            Self::CursorVec => "CursorVecWrite",
            Self::CursorSlice => "CursorSliceWrite",
            Self::Sink => "SinkWrite",
            Self::File => "IoWrite",
        }
    }

    /// The namespace that holds this writer's record.
    const fn namespace(self) -> RuntimeValue {
        match self {
            Self::File => RuntimeValue::FsFile,
            Self::Vec
            | Self::VecDeque
            | Self::Slice
            | Self::Stdout
            | Self::Stderr
            | Self::CursorVec
            | Self::CursorSlice
            | Self::Sink => RuntimeValue::Io,
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `io::Write` that `bound`, a proof of the standard library's, selects.
    pub(super) fn io_write_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if let Type::Std(StdType::Box, _) = bound.trait_ref.self_ty
            && let Some(held) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::IoWrite))
        {
            return self.trait_record(held, span);
        }
        let record = self.runtime_io_write_record(bound, span)?;
        Some(self.held_record(Counting::Write, record))
    }

    /// The runtime's own record of `io::Write` for the writer `bound`, a proof of the standard
    /// library's, proves it of. It counts in numbers.
    pub(crate) fn runtime_io_write_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // A box, and a `&mut`, write as what they reach.
        if let Type::Std(StdType::Box, _) | Type::Reference { mutable: true, .. } =
            &bound.trait_ref.self_ty
            && let Some(held) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::IoWrite))
        {
            return Some(self.runtime_record_of_borrow(
                &bound.trait_ref.self_ty,
                bound.trait_ref.trait_id,
                self.runtime_record(held, span)?,
            ));
        }
        // A buffered writer reaches its writer by the record it was made with.
        if let Type::Std(standard @ (StdType::BufWriter | StdType::LineWriter), _) =
            bound.trait_ref.self_ty.peel_references()
        {
            let namespace = if *standard == StdType::BufWriter {
                RuntimeValue::BufWriter
            } else {
                RuntimeValue::LineWriter
            };
            return Some(self.runtime_member(namespace, "Write"));
        }
        let Some(writer) = RuntimeWriter::of(&bound.trait_ref.self_ty) else {
            self.error(
                span,
                "rydshift: a resolved standard `io::Write` impl has no runtime record",
            );
            return None;
        };
        Some(self.runtime_member(writer.namespace(), writer.record()))
    }

    /// The record of `io::Write` of a trait object: each method the object's own, through the
    /// record its vtable holds by name.
    pub(super) fn io_write_vtable_record(&self, bound: &Proof) -> JsExpression<'a> {
        let bytes = Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Slice(Ty::new(Type::Int(IntType::U8)))),
        };
        // A run of `IoSlice`s, shared or mutable.
        let buffers = |mutable: bool| Type::Reference {
            mutable,
            pointee: Ty::new(Type::Slice(Ty::new(Type::Std(
                StdType::IoSlice,
                Tys::new(Vec::new()),
            )))),
        };
        self.writer_vtable_record(
            bound,
            TraitRecordMember::IoWrite,
            vec![
                (TraitMethod::Write, Some(self.compile_type(&bytes))),
                (TraitMethod::WriteAll, Some(self.compile_type(&bytes))),
                (
                    TraitMethod::WriteVectored,
                    Some(self.compile_type(&buffers(false))),
                ),
                (
                    TraitMethod::WriteAllVectored,
                    Some(self.compile_type(&buffers(true))),
                ),
                (TraitMethod::IsWriteVectored, None),
                (
                    TraitMethod::WriteFmt,
                    Some(self.runtime_type(RuntimeType::Arguments)),
                ),
                (TraitMethod::Flush, None),
            ],
        )
    }

    /// The record of `fmt::Write` of a trait object: each method the object's own, through the
    /// record its vtable holds by name.
    pub(super) fn fmt_write_vtable_record(&self, bound: &Proof) -> JsExpression<'a> {
        let text = self.compile_type(&Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Str),
        });
        self.writer_vtable_record(
            bound,
            TraitRecordMember::FmtWrite,
            vec![
                (TraitMethod::WriteStr, Some(text)),
                (TraitMethod::WriteChar, Some(self.compile_type(&Type::Char))),
                (
                    TraitMethod::WriteFmt,
                    Some(self.runtime_type(RuntimeType::Arguments)),
                ),
            ],
        )
    }

    /// The record of a writer trait of a trait object, whose vtable holds the record of the
    /// writer it erases as `held`: each of `members`, a method and what it takes beside the
    /// writer, called on the object's data.
    fn writer_vtable_record(
        &self,
        bound: &Proof,
        held: TraitRecordMember,
        members: Vec<(TraitMethod, Option<TSType<'a>>)>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let writer = "writer";
        js.object(members.into_iter().map(|(method, operand)| {
            let record = js.member(
                js.member(self.lent_object(writer), DynField::Vtable.as_str()),
                held.as_str(),
            );
            let mut params = vec![JsParam {
                name: writer.to_string(),
                ty: Some(self.lent_object_type(&bound.trait_ref.self_ty)),
                optional: false,
            }];
            // Each method takes the writer by `&mut`, and is handed a place of it.
            let mut values = vec![self.object_place(self.lent_object(writer))];
            if let Some(operand) = operand {
                params.push(JsParam {
                    name: "operand".to_string(),
                    ty: Some(operand),
                    optional: false,
                });
                values.push(js.ident("operand"));
            }
            (
                method.as_str().to_string(),
                js.arrow_expr(params, js.call(js.member(record, method.as_str()), values)),
            )
        }))
    }
}
