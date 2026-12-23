//! The runtime's witnesses of `io::Read`, `io::BufRead` and `io::Seek`: a byte slice's, a
//! cursor's of the `AsRef<[u8]>` of what it holds, `io::empty`'s and `io::repeat`'s, `Take`'s and
//! `Chain`'s of the witnesses of what they read, and Rust's impls for `&mut R` and `Box<R>`
//! through what they reach.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::SwiftCodegen;
use crate::runtime::{FsName, Reading, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

/// A trait of reading.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ReadTrait {
    Read,
    BufRead,
    Seek,
}

impl ReadTrait {
    pub(super) fn of(trait_id: TraitId) -> Option<Self> {
        if trait_id == TraitId::Std(StdTrait::IoRead) {
            Some(Self::Read)
        } else if trait_id == TraitId::Std(StdTrait::BufRead) {
            Some(Self::BufRead)
        } else if trait_id == TraitId::Std(StdTrait::Seek) {
            Some(Self::Seek)
        } else {
            None
        }
    }

    /// The runtime's witness of Rust's impl of the trait for `&mut R` and for `Box<R>`.
    const fn forwarded(self) -> (Reading, Reading) {
        match self {
            Self::Read => (Reading::MutRefIoRead, Reading::BoxIoRead),
            Self::BufRead => (Reading::MutRefBufRead, Reading::BoxBufRead),
            Self::Seek => (Reading::MutRefSeek, Reading::BoxSeek),
        }
    }
}

/// Whether `ty` is `u8`.
fn byte(ty: &Type) -> bool {
    *ty == Type::Int(IntType::U8)
}

impl SwiftCodegen<'_> {
    /// The witness of the standard library's impl of `reading` that `proof` selects.
    pub(super) fn reading_witness(
        &self,
        reading: ReadTrait,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let runtime =
            |made: Reading, arguments: Vec<SwiftType>| Some(Runtime::Reading(made).ty(arguments));
        let nested = |index: usize| -> Option<SwiftType> {
            let Some(held) = proof
                .nested
                .iter()
                .filter(|nested| nested.trait_ref.trait_id == proof.trait_ref.trait_id)
                .nth(index)
            else {
                self.error(
                    span,
                    "rydshift: an impl of reading without the impl of what it reads",
                );
                return None;
            };
            self.witness_type(held, span)
        };
        let (by_reference, by_box) = reading.forwarded();
        match (&proof.trait_ref.self_ty, reading) {
            // A `&mut` of an object of the runtime's is the object, which reads by its own witness.
            (
                Type::Reference {
                    mutable: true,
                    pointee,
                },
                _,
            ) if mutable_reference_is_object(pointee) => nested(0),
            (Type::Reference { mutable: true, .. }, _) => runtime(by_reference, vec![nested(0)?]),
            (Type::Std(StdType::Box, _), _) => runtime(by_box, vec![nested(0)?]),
            (
                Type::Reference {
                    mutable: false,
                    pointee,
                },
                ReadTrait::Read | ReadTrait::BufRead,
            ) if matches!(&**pointee, Type::Slice(element) if byte(element)) => {
                let made = if self.held_reference(&proof.trait_ref.self_ty) {
                    Reading::PlacedSliceRead
                } else {
                    Reading::SliceRead
                };
                runtime(made, Vec::new())
            }
            // A cursor reads what it holds by its `AsRef<[u8]>`, which its impl is bound by.
            (Type::Std(StdType::Cursor, _), _) => {
                let Some(viewing) = proof.nested.iter().find(|nested| {
                    nested.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
                }) else {
                    self.error(
                        span,
                        "rydshift: a cursor's impl of reading without its `AsRef<[u8]>`",
                    );
                    return None;
                };
                runtime(Reading::CursorRead, vec![self.witness_type(viewing, span)?])
            }
            (Type::Std(StdType::VecDeque, elements), ReadTrait::Read | ReadTrait::BufRead)
                if elements.first().is_some_and(byte) =>
            {
                runtime(Reading::DequeRead, Vec::new())
            }
            (Type::Std(StdType::IoEmpty, _), _) => runtime(Reading::EmptyRead, Vec::new()),
            // A file, and a shared borrow of one, read and seek by the runtime's witnesses of a
            // file.
            (file, ReadTrait::Read | ReadTrait::Seek)
                if matches!(
                    file.peel_references(),
                    Type::Std(StdType::Fs(FsType::File), _)
                ) =>
            {
                let member = if reading == ReadTrait::Read {
                    "IoRead"
                } else {
                    "Seek"
                };
                Some(
                    Runtime::Fs(FsName::File)
                        .ty(Vec::new())
                        .member(member, Vec::new()),
                )
            }
            (stream, ReadTrait::Read)
                if let Type::Std(StdType::Process(process), _) =
                    stream.peel_shared_references() =>
            {
                Some(
                    Runtime::ProcessHeld(*process)
                        .ty(Vec::new())
                        .member("IoRead", Vec::new()),
                )
            }
            // Standard input reads the one buffer the process keeps of it.
            (Type::Std(StdType::Stdin, _), ReadTrait::Read) => {
                runtime(Reading::StdinRead, Vec::new())
            }
            (
                Type::Reference {
                    mutable: false,
                    pointee,
                },
                ReadTrait::Read,
            ) if matches!(**pointee, Type::Std(StdType::Stdin, _)) => {
                runtime(Reading::StdinRead, Vec::new())
            }
            (Type::Std(StdType::StdinLock, _), ReadTrait::Read) => {
                runtime(Reading::StdinLockRead, Vec::new())
            }
            (Type::Std(StdType::StdinLock, _), ReadTrait::BufRead) => {
                runtime(Reading::StdinLockBufRead, Vec::new())
            }
            (Type::Std(StdType::IoRepeat, _), ReadTrait::Read) => {
                runtime(Reading::RepeatRead, Vec::new())
            }
            (Type::Std(StdType::IoTake, _), ReadTrait::Read) => {
                runtime(Reading::TakeRead, vec![nested(0)?])
            }
            (Type::Std(StdType::IoTake, _), ReadTrait::BufRead) => {
                runtime(Reading::TakeBufRead, vec![nested(0)?])
            }
            (Type::Std(StdType::IoTake, _), ReadTrait::Seek) => {
                runtime(Reading::TakeSeek, vec![nested(0)?])
            }
            (Type::Std(StdType::BufReader, _), ReadTrait::Read) => {
                runtime(Reading::BufReaderRead, vec![nested(0)?])
            }
            // A `BufReader` reads ahead from any reader, bound by what it reads by `Read`.
            (Type::Std(StdType::BufReader, _), ReadTrait::BufRead) => {
                let Some(read) = proof
                    .nested
                    .iter()
                    .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::IoRead))
                else {
                    self.error(
                        span,
                        "rydshift: a `BufReader`'s `BufRead` without its reader's `Read`",
                    );
                    return None;
                };
                runtime(
                    Reading::BufReaderBufRead,
                    vec![self.witness_type(read, span)?],
                )
            }
            (Type::Std(StdType::BufReader, _), ReadTrait::Seek) => {
                runtime(Reading::BufReaderSeek, vec![nested(0)?])
            }
            (Type::Std(StdType::BufWriter, _), ReadTrait::Seek) => {
                runtime(Reading::BufWriterSeek, vec![nested(0)?])
            }
            (Type::Std(StdType::IoChain, _), ReadTrait::Read) => {
                runtime(Reading::ChainRead, vec![nested(0)?, nested(1)?])
            }
            (Type::Std(StdType::IoChain, _), ReadTrait::BufRead) => {
                runtime(Reading::ChainBufRead, vec![nested(0)?, nested(1)?])
            }
            (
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
                | Type::Projection { .. },
                _,
            ) => {
                self.error(
                    span,
                    "rydshift: the standard library's impl of reading of a reader the runtime has none of",
                );
                None
            }
        }
    }

    /// The `SizeHint` of a reader of `ty`, which Rust specializes by the type: a byte slice's, an
    /// `io::empty`'s, an `io::repeat`'s, a `Take`'s, a `Chain`'s and a `BufReader`'s of what they read, a `&mut`'s
    /// and a box's of what they reach, and no hint of any other.
    pub(crate) fn reader_size_hint(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let runtime =
            |made: Reading, arguments: Vec<SwiftType>| Some(Runtime::Reading(made).ty(arguments));
        let held = |arguments: &[Type], index: usize| match arguments.get(index) {
            Some(inner) => self.reader_size_hint(inner, span),
            None => {
                self.error(span, "rydshift: a reader's size hint without what it reads");
                None
            }
        };
        match ty {
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(&**pointee, Type::Slice(element) if byte(element)) => {
                runtime(Reading::SliceHint, Vec::new())
            }
            // A `&mut` of an object of the runtime's is the object.
            Type::Reference {
                mutable: true,
                pointee,
            } if mutable_reference_is_object(pointee) => self.reader_size_hint(pointee, span),
            Type::Reference {
                mutable: true,
                pointee,
            } => runtime(
                Reading::MutRefHint,
                vec![self.reader_size_hint(pointee, span)?],
            ),
            Type::Std(StdType::IoEmpty, _) => runtime(Reading::EmptyHint, Vec::new()),
            Type::Std(StdType::IoRepeat, _) => runtime(Reading::RepeatHint, Vec::new()),
            Type::Std(StdType::IoTake, held_types) => {
                runtime(Reading::TakeHint, vec![held(held_types, 0)?])
            }
            Type::Std(StdType::BufReader, held_types) => {
                runtime(Reading::BufReaderHint, vec![held(held_types, 0)?])
            }
            Type::Std(StdType::IoChain, held_types) => runtime(
                Reading::ChainHint,
                vec![held(held_types, 0)?, held(held_types, 1)?],
            ),
            // A box of a trait object is the object, which hints nothing, as Rust's object does.
            Type::Std(StdType::Box, held_types)
                if !matches!(held_types.first(), Some(Type::TraitObject(_))) =>
            {
                runtime(Reading::BoxHint, vec![held(held_types, 0)?])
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
            | Type::Projection { .. } => {
                runtime(Reading::NoHint, vec![self.swift_type(ty, Some(span))?])
            }
        }
    }
}
