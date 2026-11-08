//! The runtime's witnesses of `io::Write`: a vector of bytes, a mutable slice of them, the
//! standard streams, and Rust's
//! impls for `&mut W` and `Box<W>`, `W`'s through what they hold.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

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
            // The blanket impls of a borrow and a box, whose proof nests that of what they hold.
            Type::Reference { mutable: true, .. } if let Some(held) = held => {
                Some(Runtime::MutRefIoWrite.ty(vec![self.witness_type(held, span)?]))
            }
            Type::Std(StdType::Box, _) if let Some(held) = held => {
                Some(Runtime::BoxIoWrite.ty(vec![self.witness_type(held, span)?]))
            }
            Type::Reference { .. }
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
            | Type::Projection { .. } => self.unsupported(
                Some(span),
                "the standard library's `io::Write` of this writer",
            ),
        }
    }
}
