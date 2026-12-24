//! The witnesses of what wraps one value: a box, whose impls are its value's but the `Clone` of
//! boxed text and paths, a `ManuallyDrop` and an `UnsafeCell`, which are what they hold but for
//! `Debug`, and the cells written once and the lazy cells, the runtime's, of what they hold.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::paths::text_clone_witness;
use super::super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty`, a type that wraps one value, given what its impl is
    /// bound by.
    pub(super) fn wrapped_value_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let nested = |index: usize| -> Option<SwiftType> {
            let Some(inner) = proof.nested.get(index) else {
                self.error(
                    span,
                    "rydshift: an impl of a generic type without its parameter's",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        let absent = || {
            self.error(
                span,
                "rydshift: rustc selected a standard witness for a trait the type does not implement",
            );
            None
        };
        match ty {
            // Boxed text and boxed paths have a `Clone` of their own, which copies what the box
            // holds.
            Type::Std(StdType::Box, held)
                if witnessed == Witnessed::Clone && held.first() == Some(&Type::Str) =>
            {
                // Where the crate reads where text lies, the copy is in storage of its own.
                if self.places_viewed_text() {
                    return Some(
                        runtime_type(Runtime::RustString, Vec::new())
                            .member("BoxedTextClone", Vec::new()),
                    );
                }
                let text = self.primitive_witness(Runtime::Str, &Type::Str, witnessed, span)?;
                Some(self.swift_type(ty, Some(span))?.member(name, vec![text]))
            }
            Type::Std(StdType::Box, held)
                if witnessed == Witnessed::Clone
                    && let Some(text) = held.first().and_then(text_clone_witness) =>
            {
                Some(self.swift_type(ty, Some(span))?.member(name, vec![text]))
            }
            // A box's impls are its value's, by the impl its value's proof selects.
            Type::Std(StdType::Box, _) => match witnessed {
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display)
                | Witnessed::Clone
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => Some(
                    self.swift_type(ty, Some(span))?
                        .member(name, vec![nested(0)?]),
                ),
                Witnessed::Format(_) | Witnessed::Copy => absent(),
            },
            // A `ManuallyDrop` is the value it holds. Only `Debug` writes the wrapper.
            Type::Std(StdType::ManuallyDrop, held) => Some(match witnessed {
                Witnessed::Format(FmtTrait::Debug) if let Some(inner) = held.first() => {
                    runtime_type(
                        Runtime::ManuallyDrop,
                        vec![self.swift_type(inner, Some(span))?],
                    )
                    .member(name, vec![nested(0)?])
                }
                Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => nested(0)?,
                Witnessed::Format(_) | Witnessed::Hasher => return absent(),
            }),
            // An `UnsafeCell` is the value it holds, and shows none of it.
            Type::Std(StdType::UnsafeCell, held) => Some(match witnessed {
                Witnessed::Format(FmtTrait::Debug) if let Some(inner) = held.first() => {
                    runtime_type(
                        Runtime::UnsafeCell,
                        vec![self.swift_type(inner, Some(span))?],
                    )
                    .member(name, Vec::new())
                }
                Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Format(_)
                | Witnessed::Hasher => return absent(),
            }),
            // A cell's `Debug`, `Clone` and `PartialEq` are the runtime's, of its value's.
            Type::Std(
                StdType::OnceCell | StdType::OnceLock | StdType::LazyCell | StdType::LazyLock,
                _,
            ) => match witnessed {
                Witnessed::Format(FmtTrait::Debug) | Witnessed::Clone | Witnessed::PartialEq => {
                    Some(
                        self.swift_type(ty, Some(span))?
                            .member(name, vec![nested(0)?]),
                    )
                }
                Witnessed::Copy
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Format(_)
                | Witnessed::Hasher => absent(),
            },
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => absent(),
        }
    }
}
