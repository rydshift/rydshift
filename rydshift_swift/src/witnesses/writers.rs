//! The runtime's witnesses of `io::Write`: a vector of bytes, a mutable slice of them, the
//! standard streams, a cursor, `io::sink` and `io::empty`, and Rust's impls for `&mut W` and
//! `Box<W>`, `W`'s through what they hold.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::SwiftCodegen;
use crate::runtime::{Reading, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's impl of `io::Write` that `proof` selects.
    pub(super) fn io_write_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let held = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::IoWrite));
        match &proof.trait_ref.self_ty {
            Type::Std(StdType::Vec, arguments)
                if matches!(arguments.as_slice(), [Type::Int(IntType::U8)]) =>
            {
                Some(Runtime::VecWrite.ty(Vec::new()))
            }
            Type::Std(StdType::VecDeque, arguments)
                if matches!(arguments.as_slice(), [Type::Int(IntType::U8)]) =>
            {
                Some(Runtime::VecDequeWrite.ty(Vec::new()))
            }
            writer @ Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::Stdout, _)) => {
                Some(Runtime::StdoutWrite.ty(vec![self.swift_type(writer, Some(span))?]))
            }
            writer @ Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::Stderr, _)) => {
                Some(Runtime::StderrWrite.ty(vec![self.swift_type(writer, Some(span))?]))
            }
            writer @ Type::Std(StdType::Stdout | StdType::StdoutLock, _) => {
                Some(Runtime::StdoutWrite.ty(vec![self.swift_type(writer, Some(span))?]))
            }
            writer @ Type::Std(StdType::Stderr | StdType::StderrLock, _) => {
                Some(Runtime::StderrWrite.ty(vec![self.swift_type(writer, Some(span))?]))
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(&**pointee, Type::Slice(element) if **element == Type::Int(IntType::U8)) => {
                Some(Runtime::SliceWrite.ty(Vec::new()))
            }
            Type::Std(StdType::Cursor, held) if let Some(written) = held.first() => {
                self.cursor_write(written, span)
            }
            // A file, and a shared borrow of one, write by the runtime's witness of a file.
            file if matches!(file.peel_references(), Type::Std(StdType::Fs(FsType::File), _))
                && !matches!(file, Type::Reference { mutable: true, .. }) =>
            {
                Some(Runtime::FsFile.ty(Vec::new()).member("IoWrite", Vec::new()))
            }
            // So do a child's standard input and a shared borrow of it.
            stream if matches!(stream.peel_shared_references(), Type::Std(StdType::Process(_), _)) => {
                Some(Runtime::ProcessHeld(ProcessType::ChildStdin).ty(Vec::new()).member("IoWrite", Vec::new()))
            }
            // A buffered writer reaches the writer it wraps by the witness it was made with.
            Type::Std(StdType::BufWriter, written) if let Some(inner) = written.first() => {
                Some(Runtime::Reading(Reading::BufWriterWrite).ty(vec![self.swift_type(inner, Some(span))?]))
            }
            Type::Std(StdType::LineWriter, written) if let Some(inner) = written.first() => {
                Some(Runtime::Reading(Reading::LineWriterWrite).ty(vec![self.swift_type(inner, Some(span))?]))
            }
            // `Sink` and `Empty` take every byte, and so do shared references to them.
            Type::Std(StdType::IoSink, _) => {
                Some(Runtime::Reading(Reading::SinkWrite).ty(vec![Runtime::Reading(Reading::IoSink).ty(Vec::new())]))
            }
            Type::Std(StdType::IoEmpty, _) => {
                Some(Runtime::Reading(Reading::SinkWrite).ty(vec![Runtime::Reading(Reading::IoEmpty).ty(Vec::new())]))
            }
            Type::Reference { mutable: false, pointee }
                if matches!(**pointee, Type::Std(StdType::IoSink | StdType::IoEmpty, _)) =>
            {
                let written = self.swift_type(pointee, Some(span))?;
                Some(Runtime::Reading(Reading::SinkWrite).ty(vec![written]))
            }
            // A `&mut` of an object of the runtime's is the object, which writes by its own witness.
            Type::Reference { mutable: true, pointee }
                if mutable_reference_is_object(pointee)
                    && let Some(held) = held =>
            {
                self.witness_type(held, span)
            }
            // The blanket impls of a borrow and a box, whose proof nests that of what they hold.
            Type::Reference { mutable: true, .. } if let Some(held) = held => {
                Some(Runtime::MutRefIoWrite.ty(vec![self.witness_type(held, span)?]))
            }
            Type::Std(StdType::Box, _) if let Some(held) = held => {
                Some(Runtime::BoxIoWrite.ty(vec![self.witness_type(held, span)?]))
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
            // The driver models no other writer of the standard library's.
            | Type::Projection { .. } => {
                self.error(
                    span,
                    "rydshift: the standard library's `io::Write` of a writer the driver models none of",
                );
                None
            }
        }
    }

    /// `Write` of a cursor of `written`: a vector, or a `&mut` of one, grown at its place; a
    /// mutable slice, an array or a boxed slice changed where its bytes are.
    fn cursor_write(&self, written: &Type, span: SpanId) -> Option<SwiftType> {
        let placed = |place: Reading| {
            Some(
                Runtime::Reading(Reading::CursorPlaceWrite)
                    .ty(vec![Runtime::Reading(place).ty(Vec::new())]),
            )
        };
        let bytes = |ty: &Type| *ty == Type::Int(IntType::U8);
        match written {
            Type::Std(StdType::Vec, elements) if elements.first().is_some_and(bytes) => {
                Some(Runtime::Reading(Reading::CursorVecWrite).ty(Vec::new()))
            }
            Type::Reference {
                mutable: true,
                pointee,
            } => match &**pointee {
                Type::Std(StdType::Vec, elements) if elements.first().is_some_and(bytes) => {
                    Some(Runtime::Reading(Reading::CursorVecWrite).ty(Vec::new()))
                }
                Type::Slice(element) if bytes(element) => placed(Reading::MutSlicePlace),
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
                | Type::Projection { .. } => self.no_cursor_write(span),
            },
            Type::Array { element, .. } if bytes(element) => placed(Reading::ArrayPlace),
            Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Slice(element)) if bytes(element)) => {
                placed(Reading::BoxSlicePlace)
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
            | Type::Projection { .. } => self.no_cursor_write(span),
        }
    }

    fn no_cursor_write(&self, span: SpanId) -> Option<SwiftType> {
        self.error(
            span,
            "rydshift: the standard library's `io::Write` of a cursor of what it writes none of",
        );
        None
    }
}
