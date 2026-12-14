//! A slice a direct call lends the island where the program holds it: the island is linked into
//! the program and shares its memory, so its export takes where the elements start and how many
//! there are, and what it changes through a mutable one is changed in place.

use rydshift_ir::island::home::Scalar;
use rydshift_ir::symbol::SpanId;

use super::{FreshNames, closure_of, island_member};
use crate::SwiftCodegen;
use crate::runtime::island::IslandMember;
use crate::swift::{Expression, Type as SwiftType};

/// What Swift imports a C pointer to elements the island only reads as.
pub(super) const SHARED_POINTER: &str = "UnsafePointer";
/// What Swift imports a C pointer to elements the island may change as.
pub(super) const MUTABLE_POINTER: &str = "UnsafeMutablePointer";

/// A slice lent for a direct call: `Island.lendSlice` or its kin hands a closure where the
/// elements start and how many there are, and the call is made inside it.
pub(super) struct LentSlice {
    member: IslandMember,
    value: Expression,
    /// The names the closure gives where the elements start and how many there are.
    pub(super) start: String,
    pub(super) length: String,
    /// The Swift type of where they start, an optional pointer, as the header's is imported.
    pointer: SwiftType,
}

impl LentSlice {
    /// `called` made inside the closure the slice is lent to, which gives what it gives, of the
    /// Swift type `given`.
    pub(super) fn around(self, called: Expression, given: SwiftType) -> Expression {
        island_member(self.member).call(vec![
            self.value,
            closure_of(
                vec![
                    (self.start, self.pointer),
                    (self.length, SwiftType::named("Swift", &["UInt"])),
                ],
                called,
                given,
            ),
        ])
    }
}

impl SwiftCodegen<'_> {
    /// `value`, a slice of `element`s, lent by `member` as a `pointer` to them, which the island
    /// reads, or changes too where it is mutable.
    pub(super) fn lent_slice(
        &self,
        member: IslandMember,
        pointer: &str,
        element: Scalar,
        value: Expression,
        names: &mut impl FreshNames,
        place: SpanId,
    ) -> Option<LentSlice> {
        let element = self.scalar_type(element, place)?;
        Some(LentSlice {
            member,
            value,
            start: names.fresh("start"),
            length: names.fresh("length"),
            pointer: SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![SwiftType::Named {
                    path: vec!["Swift".to_owned(), pointer.to_owned()],
                    arguments: vec![element],
                }],
            },
        })
    }
}
