//! The witnesses of the standard library's impls of its small value types: `Reverse`, `Bound`,
//! `PhantomData`, `Cow` and a heap's `PeekMut`, the runtime's of each, at the witnesses of what
//! their impls' bounds hold.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Witnessed;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// A small value type of the standard library's whose impls the runtime has.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Valued {
    Reverse,
    AssertUnwindSafe,
    Bound,
    PhantomData,
    Cow,
    PeekMut,
}

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty`, a value of `valued`, whose nested proofs `proof` holds.
    pub(super) fn value_witness(
        &self,
        valued: Valued,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let absent = || {
            self.error(
                span,
                "rydshift: rustc selected a standard witness for a trait the type does not implement",
            );
            None
        };
        // What each bound of the impl holds, by the impl's witness of it, in the order the impl
        // lists them, which is the order the runtime's witness takes them in.
        let held = || -> Option<Vec<SwiftType>> {
            proof
                .nested
                .iter()
                // A `Copy` proof also carries `Clone`, its supertrait. The derived wrapper's
                // `Copy` witness takes only the field's `Copy` witness.
                .filter(|nested| {
                    witnessed != Witnessed::Copy
                        || nested.trait_ref.trait_id == TraitId::Std(StdTrait::Copy)
                })
                .enumerate()
                .map(|(position, nested)| {
                    // The first is of what a `Cow` borrows, as its borrow holds it.
                    if valued == Valued::Cow
                        && position == 0
                        && nested.trait_ref.trait_id != TraitId::Std(StdTrait::ToOwned)
                    {
                        self.cow_borrow_witness(nested, span)
                    } else if nested.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned) {
                        self.cow_owning(&nested.trait_ref.self_ty, nested, span)
                    } else {
                        self.witness_type(nested, span)
                    }
                })
                .collect()
        };
        let made = || Some(self.swift_type(ty, Some(span))?.member(name, held()?));
        match valued {
            // `Reverse` is what it holds, compared the other way round.
            Valued::Reverse => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => made(),
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
            // The wrapper's only derived value operation writes its name and held value.
            Valued::AssertUnwindSafe => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => made(),
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            Valued::Bound => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::Hash => made(),
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => absent(),
            },
            Valued::Cow => match witnessed {
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display)
                | Witnessed::Clone
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => made(),
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::Hasher => absent(),
            },
            // A heap's guard writes its name and the greatest element, by the element's `Debug`
            // alone of the `Ord` and the `Debug` its impl is bounded by.
            Valued::PeekMut => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => {
                    let Some(debug) = proof.nested.iter().find(|nested| {
                        nested.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
                    }) else {
                        self.error(
                            span,
                            "rydshift: the `Debug` of a `PeekMut` without its element's",
                        );
                        return None;
                    };
                    Some(
                        self.swift_type(ty, Some(span))?
                            .member(name, vec![self.witness_type(debug, span)?]),
                    )
                }
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => absent(),
            },
            // A marker holds nothing its impls read.
            Valued::PhantomData => match witnessed {
                Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => {
                    Some(Runtime::PhantomData.ty(Vec::new()).member(name, Vec::new()))
                }
                Witnessed::Format(_) | Witnessed::Hasher => absent(),
            },
        }
    }
}
