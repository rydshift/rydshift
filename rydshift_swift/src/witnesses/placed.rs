//! The witnesses of the lending traits for the standard library's collections in a crate that makes
//! addresses: each impl's own beside how what the collection holds is laid out, which generic code
//! places what it is lent by.

use rydshift_ir::body::LaidElements;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::conversions::Library;
use super::runtime_type;
use crate::SwiftCodegen;
use crate::calls::indexing::generic::slice_index_of;
use crate::runtime::{PlacedName, Runtime};
use crate::swift::Type as SwiftType;
use crate::types::changed_in_place;

/// Whether `library` lends to change.
fn lends_to_change(library: Library) -> bool {
    matches!(
        library,
        Library::IndexMut
            | Library::DerefMut
            | Library::View(ViewTrait::AsMut | ViewTrait::BorrowMut)
    )
}

/// The first of the parts of a standard collection.
fn first_part(parts: &[Type]) -> Option<&Type> {
    parts.first()
}

impl SwiftCodegen<'_> {
    /// `own`, the witness of the impl of `library` `proof` selects, as the one that says where what
    /// it lends lies where the driver laid out what the collection holds.
    pub(super) fn placed_witness(
        &self,
        library: Library,
        proof: &Proof,
        own: SwiftType,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(elements) = &proof.elements else {
            return Some(own);
        };
        let held = &proof.trait_ref.self_ty;
        let row = match held {
            Type::Std(StdType::Vec, parts) => {
                first_part(parts).map(|element| (Runtime::VecRangeAccess, element))
            }
            Type::Array { element, .. } => Some((Runtime::ArrayRangeAccess, &**element)),
            Type::Slice(element) => Some((Runtime::SliceRangeAccess, &**element)),
            _ => None,
        };
        let indexes = matches!(library, Library::Index | Library::IndexMut);
        if let Some((access, element)) = row {
            let access = runtime_type(access, vec![self.swift_type(element, Some(span))?]);
            return if indexes {
                self.placed_row_index(library, proof, (own, access, element), elements, span)
            } else {
                self.placed_row_view(library, proof, (own, access), elements, span)
            };
        }
        if let Type::Std(StdType::LazyCell | StdType::LazyLock, parts) = held
            && let Some(element) = first_part(parts)
        {
            let element = self.swift_type(element, Some(span))?;
            let laid = self.laid_kind(elements, span)?;
            return Some(if lends_to_change(library) {
                runtime_type(
                    Runtime::Placed(PlacedName::LazyMut),
                    vec![own, element, laid],
                )
            } else {
                runtime_type(Runtime::Placed(PlacedName::Lazy), vec![element, laid])
            });
        }
        if !indexes {
            return Some(own);
        }
        let laid = self.laid_kind(elements, span)?;
        match held {
            Type::Std(StdType::VecDeque, parts) if let Some(element) = first_part(parts) => {
                let mut arguments = vec![self.swift_type(element, Some(span))?];
                arguments.push(laid);
                let name = if lends_to_change(library) {
                    arguments.insert(0, own);
                    PlacedName::DequeIndexMut
                } else {
                    PlacedName::DequeIndex
                };
                Some(runtime_type(Runtime::Placed(name), arguments))
            }
            Type::Std(StdType::HashMap | StdType::BTreeMap, _)
                if let SwiftType::Named { mut arguments, .. } = own =>
            {
                let name = if matches!(held, Type::Std(StdType::HashMap, _)) {
                    PlacedName::HashMapIndex
                } else {
                    PlacedName::BTreeMapIndex
                };
                arguments.push(laid);
                Some(runtime_type(Runtime::Placed(name), arguments))
            }
            _ => Some(own),
        }
    }

    /// `own`, the witness of an `Index`, as the one handed the key of a map as the crate holds a
    /// reference to one: as the place it was made of where the crate keeps that.
    pub(super) fn keyed_witness(
        &self,
        proof: &Proof,
        own: SwiftType,
        span: SpanId,
    ) -> Option<SwiftType> {
        let key = self.library_argument(proof, span)?;
        let Type::Reference { pointee, .. } = key else {
            return Some(own);
        };
        if !self.held_reference(key) {
            return Some(own);
        }
        Some(match &**pointee {
            Type::Slice(element) => runtime_type(
                Runtime::Placed(PlacedName::IndexByRow),
                vec![own, self.swift_type(element, Some(span))?],
            ),
            _ => runtime_type(Runtime::Placed(PlacedName::IndexByPlace), vec![own]),
        })
    }

    /// The witness of the `Index` or `IndexMut` of a row, by what its `SliceIndex` reaches.
    fn placed_row_index(
        &self,
        library: Library,
        proof: &Proof,
        (own, access, element): (SwiftType, SwiftType, &Type),
        elements: &LaidElements,
        span: SpanId,
    ) -> Option<SwiftType> {
        let index = self.library_argument(proof, span)?;
        let indexing = match slice_index_of(&proof.nested) {
            Some(indexing) if matches!(index, Type::Parameter(_) | Type::Projection { .. }) => {
                self.witness_type(indexing, span)?
            }
            _ => self.slice_index_by(element, index, changed_in_place(element), span)?,
        };
        let name = if lends_to_change(library) {
            PlacedName::IndexMut
        } else {
            PlacedName::Index
        };
        let mut arguments = vec![own, access];
        arguments.push(self.laid_kind(elements, span)?);
        arguments.push(indexing);
        Some(runtime_type(Runtime::Placed(name), arguments))
    }

    /// The witness of a view of a row as the slice of all of it, or `own` where it is viewed as
    /// another type.
    fn placed_row_view(
        &self,
        library: Library,
        proof: &Proof,
        (own, access): (SwiftType, SwiftType),
        elements: &LaidElements,
        span: SpanId,
    ) -> Option<SwiftType> {
        let held = &proof.trait_ref.self_ty;
        let viewed = match library {
            Library::View(_) => matches!(self.library_argument(proof, span)?, Type::Slice(_)),
            _ => true,
        };
        if !viewed || matches!(held, Type::Slice(_)) {
            return Some(own);
        }
        let name = if lends_to_change(library) {
            PlacedName::RowMut
        } else {
            PlacedName::Row
        };
        let mut arguments = vec![access];
        arguments.push(self.laid_kind(elements, span)?);
        Some(runtime_type(Runtime::Placed(name), arguments))
    }
}
