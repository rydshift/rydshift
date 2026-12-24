//! The witnesses of the standard library's `From`: a value as itself, one primitive as another
//! that holds each of its values, and the runtime's families of conversions between owned
//! values, each handed how it reads what it converts.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::non_zero::integer_of;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::super::runtime_type;
use super::net::net_from;
use super::shared::stream_from;
use crate::SwiftCodegen;
use crate::runtime::{Conversion, Reading, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::{float, integer};
use crate::witnesses::descriptors::descriptor_from;

/// How a family of conversions reads the elements of what it converts: given up, or borrowed and
/// cloned.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Elements {
    Owned,
    Borrowed,
}

/// The runtime's reader of the text `source` is, where it is text a `From` reads.
pub(super) fn text_read(source: &Type) -> Option<Conversion> {
    let string = |ty: &Type| matches!(ty, Type::Std(StdType::String, _));
    if let Type::Reference { mutable, pointee } = source {
        return match (mutable, pointee.as_ref()) {
            (false, Type::Str) => Some(Conversion::ReadStr),
            (true, Type::Str) => Some(Conversion::ReadMutStr),
            (false, lent) if string(lent) => Some(Conversion::ReadString),
            (false | true, _) => None,
        };
    }
    if string(source) {
        return Some(Conversion::ReadString);
    }
    matches!(source, Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str))
        .then_some(Conversion::ReadBoxStr)
}

/// The runtime's reader of the `element`s `source` holds, and whether it gives them up or lends
/// them, where it is elements a `From` reads.
fn elements_read(source: &Type, element: &Type) -> Option<(Conversion, Elements)> {
    let (lent, held) = match source {
        Type::Reference { mutable, pointee } => (Some(*mutable), pointee.as_ref()),
        Type::Unit
        | Type::RawPointer { .. }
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
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => (None, source),
    };
    let of_element = |part: &Type| *part == *element;
    let array = matches!(held, Type::Array { element: part, .. } if of_element(part));
    let vector =
        matches!(held, Type::Std(StdType::Vec, parts) if parts.first().is_some_and(of_element));
    let slice = matches!(held, Type::Slice(part) if of_element(part));
    let boxed = matches!(
        held,
        Type::Std(StdType::Box, parts) if matches!(parts.first(), Some(Type::Slice(part)) if of_element(part))
    );
    let read = match lent {
        None if array => (Conversion::ReadArray, Elements::Owned),
        None if vector => (Conversion::ReadVec, Elements::Owned),
        None if boxed => (Conversion::ReadBoxSlice, Elements::Owned),
        Some(false) if slice => (Conversion::ReadSlice, Elements::Borrowed),
        Some(true) if slice => (Conversion::ReadMutSlice, Elements::Borrowed),
        Some(false) if array => (Conversion::ReadArray, Elements::Borrowed),
        Some(true) if array => (Conversion::ReadMutArray, Elements::Borrowed),
        Some(false) if vector => (Conversion::ReadVec, Elements::Borrowed),
        None | Some(false | true) => return None,
    };
    Some(read)
}

/// The element of what a slice-holding `target` holds: a vector's, or a boxed, shared or
/// copied-on-write slice's.
fn slice_element(target: &Type) -> Option<(Made, &Type)> {
    if let Type::Std(StdType::Vec, parts) = target {
        return parts.first().map(|element| (Made::Vec, element));
    }
    let Type::Std(std_type, parts) = target else {
        return None;
    };
    let Some(Type::Slice(element)) = parts.first() else {
        return None;
    };
    let made = if *std_type == StdType::Box {
        Made::Box
    } else if *std_type == StdType::Rc {
        Made::Rc
    } else if *std_type == StdType::Cow {
        Made::Cow
    } else {
        return None;
    };
    Some((made, element.as_ref()))
}

/// What holds the elements a `From` makes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Made {
    Vec,
    Box,
    Rc,
    Cow,
}

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `From` that `proof` selects.
    pub(super) fn witness_from(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let target = integer_of(&proof.trait_ref.self_ty);
        let source = integer_of(self.library_argument(proof, span)?);
        if source == target {
            return Some(runtime_type(
                Runtime::Reflexive,
                vec![self.swift_type(target, Some(span))?],
            ));
        }
        if let Some(address) = net_from(source, target) {
            return Some(address);
        }
        if let Some(waker) = self.waker_from(source, target, proof, span) {
            return waker;
        }
        if let Some(stream) = stream_from(source, target) {
            return Some(stream);
        }
        if let Some(descriptor) = descriptor_from(source, target) {
            return Some(descriptor);
        }
        if let Some(primitive) = self.primitive_from(source, target, span) {
            return Some(primitive);
        }
        if let Some(owned) = self.text_from(proof, source, target, span) {
            return owned;
        }
        if let Some(owned) = self.elements_from(proof, source, target, span) {
            return owned;
        }
        if let Some(gathered) = self.gathered_from(proof, source, target, span) {
            return gathered;
        }
        if let Some(held) = self.held_from(source, target, span) {
            return held;
        }
        if let Some(shaped) = self.tuple_array_from(source, target, span) {
            return shaped;
        }
        if let Some(boxed) = self.error_box_from(proof, source, target, span) {
            return boxed;
        }
        self.unsupported(
            Some(span),
            "the standard library's `From` of this type handed on as a witness",
        )
    }

    /// One primitive as another that holds each of its values, an error of its kind, an exit
    /// code of its byte, or a vector of a deque's, a heap's or a string's buffer.
    fn primitive_from(&self, source: &Type, target: &Type, span: SpanId) -> Option<SwiftType> {
        Some(match (source, target) {
            (Type::Int(from), Type::Int(to)) => {
                runtime_type(Runtime::IntegerFrom, vec![integer(*from), integer(*to)])
            }
            (Type::Bool, Type::Int(to)) => {
                runtime_type(Runtime::IntegerFromBool, vec![integer(*to)])
            }
            (Type::Bool, Type::Float(to)) => runtime_type(Runtime::FloatFromBool, vec![float(*to)]),
            (Type::Char, Type::Int(to)) => {
                runtime_type(Runtime::IntegerFromChar, vec![integer(*to)])
            }
            (Type::Int(IntType::U8), Type::Char) => runtime_type(Runtime::CharFromByte, Vec::new()),
            (Type::Int(from), Type::Float(to)) => {
                runtime_type(Runtime::FloatFromInteger, vec![integer(*from), float(*to)])
            }
            (Type::Float(from), Type::Float(to)) => {
                runtime_type(Runtime::FloatFromFloat, vec![float(*from), float(*to)])
            }
            (Type::Char, Type::Std(StdType::String, _)) => {
                runtime_type(Runtime::StringFromChar, Vec::new())
            }
            (Type::Std(StdType::IoErrorKind, _), Type::Std(StdType::IoError, _)) => {
                runtime_type(Runtime::IoErrorFromKind, Vec::new())
            }
            // The error of a writer given back, the writer dropped.
            (Type::Std(StdType::IntoInnerError, held), Type::Std(StdType::IoError, _)) => {
                runtime_type(
                    Runtime::Reading(Reading::IoErrorFromIntoInnerError),
                    vec![self.drop_glue_type(held.first()?, span)?],
                )
            }
            (Type::Int(IntType::U8), Type::Std(StdType::ExitCode, _)) => {
                runtime_type(Runtime::ExitCodeFromByte, Vec::new())
            }
            (Type::Std(StdType::String, _), Type::Std(StdType::Vec, held))
                if held.as_slice() == [Type::Int(IntType::U8)] =>
            {
                // The string's buffer, where it lies where the crate reads where.
                let witness = runtime_type(Runtime::StringIntoVec, Vec::new());
                if self.places_viewed_text() {
                    witness.member("Placed", Vec::new())
                } else {
                    witness
                }
            }
            (
                Type::Std(StdType::VecDeque | StdType::BinaryHeap, held),
                Type::Std(StdType::Vec, _),
            ) => {
                let namespace = if matches!(source, Type::Std(StdType::VecDeque, _)) {
                    Runtime::VecFromDeque
                } else {
                    Runtime::VecFromHeap
                };
                runtime_type(namespace, vec![self.swift_type(held.first()?, Some(span))?])
            }
            (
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
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Host(_),
                _,
            ) => {
                return None;
            }
        })
    }

    /// Text, or what holds it, of text: a `String`, a boxed or shared `str`, the bytes of text,
    /// or a `Cow` of it. `None` where `target` is no text a `From` makes of `source`.
    fn text_from(
        &self,
        proof: &Proof,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        if let Some(placed) = self
            .placed_boxed_text_from(source, target)
            .or_else(|| self.placed_owned_text_from(source, target))
        {
            return Some(Some(placed));
        }
        let cow_of_text =
            matches!(source, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str));
        let read =
            || -> Option<SwiftType> { Some(Conversion::read(text_read(source)?, Vec::new())) };
        let made = |family: Conversion, extra: Vec<SwiftType>| -> Option<Option<SwiftType>> {
            let reader = read()?;
            Some(Some(runtime_type(
                Runtime::Conversion(family),
                std::iter::once(reader).chain(extra).collect(),
            )))
        };
        match target {
            Type::Std(StdType::String, _) if cow_of_text => Some(Some(runtime_type(
                Runtime::Conversion(Conversion::StringOfCow),
                Vec::new(),
            ))),
            Type::Std(StdType::String, _) => made(Conversion::StringOfText, Vec::new()),
            Type::Std(std_type @ (StdType::Box | StdType::Rc), parts)
                if parts.first() == Some(&Type::Str) =>
            {
                let (of_cow, of_text) = if *std_type == StdType::Box {
                    (Conversion::BoxOfCowText, Conversion::BoxOfText)
                } else {
                    (Conversion::RcOfCowText, Conversion::RcOfText)
                };
                if cow_of_text {
                    return Some(Some(runtime_type(Runtime::Conversion(of_cow), Vec::new())));
                }
                made(of_text, Vec::new())
            }
            Type::Std(StdType::Vec, parts)
                if parts.as_slice() == [Type::Int(IntType::U8)]
                    && matches!(source, Type::Reference { .. }) =>
            {
                let items = self.table_items_kind(proof, span);
                made(Conversion::BytesOfText, vec![items?])
            }
            Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str) => {
                if matches!(source, Type::Std(StdType::String, _)) {
                    return Some(Some(runtime_type(
                        Runtime::Conversion(Conversion::CowOfOwned),
                        vec![
                            self.swift_type(&Type::Str, Some(span))?,
                            self.swift_type(source, Some(span))?,
                        ],
                    )));
                }
                made(Conversion::CowOfText, Vec::new())
            }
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
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => None,
        }
    }

    /// A vector, a boxed or shared slice or a `Cow` of a slice, of the elements an array, a
    /// vector or a boxed slice gives up, of a clone of each a borrow lends, or of what a `Cow`
    /// owns or borrows. `None` where `target` holds no elements a `From` makes of `source`.
    fn elements_from(
        &self,
        proof: &Proof,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let (made, element) = slice_element(target)?;
        let swift = |ty: &Type| self.swift_type(ty, Some(span));
        let conversion = |family: Conversion, arguments: Vec<SwiftType>| {
            Some(runtime_type(Runtime::Conversion(family), arguments))
        };
        let clone = || -> Option<SwiftType> {
            let Some(cloned) = proof.conversion_clone() else {
                self.error(
                    span,
                    "rydshift: a conversion that clones without the `Clone` it clones by",
                );
                return None;
            };
            self.witness_type(cloned, span)
        };
        // A `Cow` of a slice converts what it owns or a clone of what it borrows.
        if let Type::Std(StdType::Cow, parts) = source
            && matches!(parts.first(), Some(Type::Slice(held)) if **held == *element)
        {
            let family = match made {
                Made::Vec => Conversion::VecOfCow,
                Made::Box => Conversion::BoxOfCow,
                Made::Rc => Conversion::RcOfCow,
                Made::Cow => return None,
            };
            let mut arguments = vec![swift(element)?, clone()?];
            if made == Made::Vec {
                arguments.push(self.table_items_kind(proof, span)?);
            }
            arguments.push(self.drop_glue_type(element, span)?);
            return Some(conversion(family, arguments));
        }
        if made == Made::Cow && matches!(source, Type::Std(StdType::Vec, _)) {
            return Some(conversion(
                Conversion::CowOfOwned,
                vec![
                    swift(&Type::Slice(Ty::new(element.clone())))?,
                    swift(source)?,
                ],
            ));
        }
        let (read, elements) = elements_read(source, element)?;
        // A shared reference that keeps its place is read as a mutable one is.
        let read = match read {
            Conversion::ReadSlice if self.held_reference(source) => Conversion::ReadMutSlice,
            Conversion::ReadArray
                if matches!(source, Type::Reference { mutable: false, .. })
                    && self.held_reference(source) =>
            {
                Conversion::ReadMutArray
            }
            read => read,
        };
        let reader = Conversion::read(read, vec![swift(element)?]);
        let witness = match (made, elements) {
            (Made::Vec, Elements::Owned) => conversion(
                Conversion::VecOfElements,
                vec![reader, self.table_items_kind(proof, span)?],
            ),
            (Made::Box, Elements::Owned) => conversion(Conversion::BoxOfElements, vec![reader]),
            (Made::Rc, Elements::Owned) => conversion(Conversion::RcOfElements, vec![reader]),
            (Made::Cow, Elements::Borrowed) => conversion(Conversion::CowOfElements, vec![reader]),
            (Made::Vec, Elements::Borrowed) => conversion(
                Conversion::VecOfClones,
                vec![
                    reader,
                    clone()?,
                    self.table_items_kind(proof, span)?,
                    self.drop_glue_type(element, span)?,
                ],
            ),
            (Made::Box | Made::Rc, Elements::Borrowed) => {
                let family = if made == Made::Box {
                    Conversion::BoxOfClones
                } else {
                    Conversion::RcOfClones
                };
                conversion(
                    family,
                    vec![reader, clone()?, self.drop_glue_type(element, span)?],
                )
            }
            (Made::Cow, Elements::Owned) => return None,
        };
        Some(witness)
    }

    /// A map, a set, a deque or a heap of what an array or a vector gives up: gathered as the
    /// collection's `FromIterator` gathers the source's `IntoIterator`, by the proofs that build
    /// it. `None` where `target` is no such collection of `source`.
    fn gathered_from(
        &self,
        proof: &Proof,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        CollectionKind::of(target)?;
        let item = if let Type::Array { element, .. } = source {
            element.as_ref()
        } else if let Type::Std(StdType::Vec, parts) = source {
            parts.first()?
        } else {
            return None;
        };
        let mut gathering = Proof::standard(
            TraitRef::of_types(
                TraitId::Std(StdTrait::FromIterator),
                target.clone(),
                vec![item.clone()],
            ),
            proof.nested.to_vec(),
        );
        gathering.layouts = proof.layouts;
        let given = Proof::standard(
            TraitRef {
                trait_id: TraitId::Std(StdTrait::IntoIterator),
                self_ty: source.clone(),
                arguments: Vec::new(),
            },
            Vec::new(),
        );
        Some(Some(runtime_type(
            Runtime::Conversion(Conversion::FromByGathering),
            vec![
                self.witness_type(&gathering, span)?,
                self.witness_type(&given, span)?,
            ],
        )))
    }
}

impl Conversion {
    /// The runtime's reader `self` names, generic at `arguments`.
    pub(super) fn read(self, arguments: Vec<SwiftType>) -> SwiftType {
        runtime_type(Runtime::Conversion(self), arguments)
    }
}
