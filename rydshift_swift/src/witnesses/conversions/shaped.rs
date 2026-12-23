//! The witnesses of the standard library's `From` that are made of what holds the value: a
//! pointer, a cell, a lock, an option or a poll of it, and an option of a borrow of what a
//! borrowed option holds; an array of a tuple of its length and a tuple of an array; and the
//! `Box<dyn Error>` made of an error or of text.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{ArrayLength, Type};

use super::super::runtime_type;
use super::from::text_read;
use crate::SwiftCodegen;
use crate::items::objects::errors::boxes_error;
use crate::runtime::{Conversion, MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::mutable_reference_is_object;

/// The arities of the tuples an array converts to and from.
const TUPLE_ARITIES: std::ops::RangeInclusive<usize> = 1..=12;

impl SwiftCodegen<'_> {
    /// What holds `source` made of it, or an option of a borrow of what a borrowed option holds.
    /// `None` where `target` holds no `source`.
    pub(super) fn held_from(
        &self,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Std(std_type, parts) = target else {
            return None;
        };
        let held = parts.first()?;
        let swift = |ty: &Type| self.swift_type(ty, Some(span));
        // A boxed function is the runtime's object of it, made otherwise.
        let pointer = matches!(std_type, StdType::Box | StdType::Rc)
            && matches!(source, Type::Function { .. });
        if held == source && !pointer {
            let (_, family) = HOLDERS.iter().find(|(holder, _)| holder == std_type)?;
            let family = *family;
            return Some(Some(runtime_type(
                Runtime::Conversion(family),
                vec![swift(source)?],
            )));
        }
        // A box gives up what it holds to the `Rc` or `Arc` made of it. A boxed function is the
        // runtime's object of it, which no `Rc` of one holds.
        if *std_type == StdType::Rc
            && let Type::Std(StdType::Box, boxed) = source
            && boxed.first() == Some(held)
            && !matches!(held, Type::Function { .. })
        {
            return Some(Some(runtime_type(
                Runtime::Conversion(Conversion::RcFromBox),
                vec![swift(held)?],
            )));
        }
        // `From<&Option<T>>` of `Option<&T>` and `From<&mut Option<T>>` of `Option<&mut T>`.
        if *std_type == StdType::Option
            && let Type::Reference { mutable, pointee } = source
            && let Type::Std(StdType::Option, payloads) = pointee.as_ref()
            && let Some(payload) = payloads.first()
            && let Type::Reference {
                mutable: lent,
                pointee: lent_payload,
            } = held
            && lent == mutable
            && **lent_payload == *payload
        {
            let family = if !*mutable {
                Conversion::OptionOfShared
            } else if mutable_reference_is_object(payload) {
                Conversion::OptionLentObject
            } else {
                Conversion::OptionLentPlace
            };
            return Some(Some(runtime_type(
                Runtime::Conversion(family),
                vec![swift(payload)?],
            )));
        }
        None
    }

    /// An array of a tuple of its length, or a tuple of an array, each of its elements in order.
    /// `None` where neither is a tuple of the other's elements.
    pub(super) fn tuple_array_from(
        &self,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let (element, length, parts, name) =
            if let (Type::Tuple(parts), Type::Array { element, length }) = (source, target) {
                (element, length, parts, "ArrayOfTuple")
            } else if let (Type::Array { element, length }, Type::Tuple(parts)) = (source, target) {
                (element, length, parts, "TupleOfArray")
            } else {
                return None;
            };
        let ArrayLength::Constant(length) = length else {
            return None;
        };
        let arity = parts.len();
        if usize::try_from(*length).ok()? != arity
            || !TUPLE_ARITIES.contains(&arity)
            || parts.iter().any(|part| part != element.as_ref())
        {
            return None;
        }
        Some(Some(SwiftType::Named {
            path: vec![MODULE.to_owned(), format!("{name}{arity}")],
            arguments: vec![self.swift_type(element, Some(span))?],
        }))
    }

    /// The `Box<dyn Error>` of an error, by its impl of `Error` and its glue, or of text, by
    /// how the text is read. `None` where `target` is no such box.
    pub(super) fn error_box_from(
        &self,
        proof: &Proof,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        if !boxes_error(target) {
            return None;
        }
        if matches!(source, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str)) {
            return Some(Some(runtime_type(
                Runtime::Conversion(Conversion::BoxErrorOfCowText),
                Vec::new(),
            )));
        }
        if let Some(read) = text_read(source) {
            return Some(Some(runtime_type(
                Runtime::Conversion(Conversion::BoxErrorOfText),
                vec![runtime_type(Runtime::Conversion(read), Vec::new())],
            )));
        }
        let Some(error) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Error))
        else {
            self.error(
                span,
                "rydshift: a `Box<dyn Error>` made of an error without its `Error` proof",
            );
            return Some(None);
        };
        // The layout of the error, which the proof carries and the object keeps.
        let Some(site) = proof.layouts else {
            self.error(
                span,
                "rydshift: a `Box<dyn Error>` conversion without the layout of the error it boxes",
            );
            return Some(None);
        };
        Some(Some(runtime_type(
            Runtime::Conversion(Conversion::BoxErrorOfValue),
            vec![
                self.witness_type(error, span)?,
                self.drop_glue_type(source, span)?,
                self.handed_layout_kind(site, span)?,
            ],
        )))
    }
}

/// What holds a value made of it by its `From<T>`, and the runtime's witness of that `From`.
const HOLDERS: [(StdType, Conversion); 11] = [
    (StdType::Box, Conversion::BoxFromValue),
    (StdType::Rc, Conversion::RcFromValue),
    (StdType::Cell, Conversion::CellFromValue),
    (StdType::RefCell, Conversion::RefCellFromValue),
    (StdType::Mutex, Conversion::MutexFromValue),
    (StdType::RwLock, Conversion::RwLockFromValue),
    (StdType::Atomic, Conversion::AtomicFromValue),
    (StdType::Option, Conversion::OptionFromValue),
    (StdType::Poll, Conversion::PollFromValue),
    (StdType::OnceCell, Conversion::OnceCellFromValue),
    (StdType::OnceLock, Conversion::OnceLockFromValue),
];
