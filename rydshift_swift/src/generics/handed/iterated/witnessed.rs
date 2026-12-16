//! The witnesses a call, or an impl's witness, hands at the views of iterators: each bound of a
//! parameter handed a view at the view, a bound of the standard library's first, as none takes
//! another bound's witness, then each of the crate's, whose forwarder takes the witness of each
//! bound its trait declares on a member the callee holds otherwise: the one handed for it at the
//! callee's form, or, where none is, the one written at that form from the proof at the caller's
//! types the bound's proof carries of it.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::forwarded::{Forwarded, MemberBound, MemberHeld};
use super::{Iterated, Seen, View, iterated_param};
use crate::SwiftCodegen;
use crate::generics::proofs::Taken;
use crate::swift::Type as SwiftType;
use crate::witnesses::Witnessed;

/// What a view's forwarder meets where the proof of a bound of the crate's carries none of a
/// bound its trait declares on a member: the driver proves each, at the bound's types.
const UNPROVED: &str = "rydshift: a view of an iterator handed without the proof of a bound a trait of the crate's declares on what it names";

/// What a view's forwarder of `forwarded`'s bound is written for: the bound, the view of the
/// parameter it bounds among `iterated`, and what the call hands for each bound of the callee's,
/// `handed`.
#[derive(Clone, Copy)]
pub(super) struct Handing<'handing> {
    pub(super) forwarded: &'handing Forwarded,
    pub(super) view: &'handing View,
    pub(super) iterated: &'handing [Iterated],
    pub(super) handed: &'handing dyn Fn(&TraitRef) -> Option<SwiftType>,
}

impl SwiftCodegen<'_> {
    /// The witness at the view of each of `handed`, the bounds a call hands a witness of with the
    /// proof of each, whose witnesses are `originals`, where it is of a parameter handed a view
    /// among `iterated`.
    pub(crate) fn viewed_witnesses(
        &self,
        iterated: &[Iterated],
        handed: &[(&TraitRef, Option<&Proof>)],
        originals: &[Option<SwiftType>],
        span: SpanId,
    ) -> Option<Vec<Option<SwiftType>>> {
        let is_viewed = |bound: &TraitRef| {
            matches!(&bound.self_ty, Type::Parameter(param)
                if iterated_param(iterated, param).is_some())
        };
        let mut viewed: Vec<Option<SwiftType>> = vec![None; handed.len()];
        // What the call hands for a bound at the callee's form: its witness at the view, once a
        // pass made it, where the bound is of a parameter handed one.
        let mut current: Vec<Option<SwiftType>> = originals.to_vec();
        for crate_traits in [false, true] {
            let known = current.clone();
            let handed_for = |wanted: &TraitRef| {
                let position = handed.iter().position(|(bound, _)| *bound == wanted)?;
                if is_viewed(wanted) && viewed.get(position).is_none_or(Option::is_none) {
                    return None;
                }
                known.get(position).cloned().flatten()
            };
            let mut made = Vec::new();
            for (position, (bound, proof)) in handed.iter().enumerate() {
                if matches!(bound.trait_id, TraitId::User(_)) != crate_traits {
                    continue;
                }
                let Some(Some(caller)) = originals.get(position) else {
                    continue;
                };
                if let Some(witness) = self.crossing_view_witness(
                    iterated,
                    (bound, caller, *proof),
                    &handed_for,
                    span,
                )? {
                    made.push((position, witness));
                }
            }
            for (position, witness) in made {
                if let Some(slot) = current.get_mut(position) {
                    *slot = Some(witness.clone());
                }
                if let Some(slot) = viewed.get_mut(position) {
                    *slot = Some(witness);
                }
            }
        }
        Some(viewed)
    }

    /// The witness at `view` of `forwarded`'s bound, a bound of a parameter handed `view`
    /// among `iterated`, of which `caller` is the caller's iterator's own and `proof` the proof at
    /// the caller's types: each bound of a member its forwarder takes the witness of at the
    /// callee's form, the one `handed` gives where the call hands it.
    pub(super) fn forwarded_view_witness(
        &self,
        iterated: &[Iterated],
        (view, forwarded): (&View, &Forwarded),
        (caller, proof): (&SwiftType, Option<&Proof>),
        handed: &dyn Fn(&TraitRef) -> Option<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let mut seen_bounds = Vec::new();
        for member in &forwarded.bounds {
            let Some(member) = member else {
                seen_bounds.push(None);
                continue;
            };
            let witness = match handed(&member.bound) {
                Some(witness) => witness,
                None => self.member_witness(iterated, member, proof, handed, span)?,
            };
            seen_bounds.push(Some(witness));
        }
        let instances = match forwarded.bound.trait_id {
            TraitId::User(symbol) => {
                let Some(trait_item) = self.context.index.trait_item(symbol) else {
                    self.error(span, "rydshift: a trait the crate does not have");
                    return None;
                };
                let handing = Handing {
                    forwarded,
                    view,
                    iterated,
                    handed,
                };
                Some(self.object_instances(trait_item, handing, proof, span)?)
            }
            TraitId::Std(_) => None,
        };
        self.crossed_view_witness(
            view,
            &forwarded.bound,
            caller,
            Seen {
                members: &forwarded.seen,
                callers: &forwarded.callers,
                bounds: &seen_bounds,
                objects: instances.as_ref(),
            },
            span,
        )
    }

    /// The witness at the callee's form of `member`, a bound a trait of the crate's declares on a
    /// member the callee holds otherwise, which the call does not hand, from the proof at the
    /// caller's types `proof`, the bound's, carries of it: a function's `Clone` or `Copy` as a
    /// call hands it for a bound of the callee's, and the view's witness of a bound of the view.
    fn member_witness(
        &self,
        iterated: &[Iterated],
        member: &MemberBound,
        proof: Option<&Proof>,
        handed: &dyn Fn(&TraitRef) -> Option<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(found) = proof.and_then(|proof| {
            proof
                .members
                .iter()
                .find(|held| held.trait_ref == member.at_caller)
        }) else {
            self.error(span, UNPROVED);
            return None;
        };
        match &member.held {
            MemberHeld::Function {
                param,
                located,
                callables,
                owning,
            } => {
                if !matches!(
                    Witnessed::of(member.bound.trait_id),
                    Some(Witnessed::Clone | Witnessed::Copy)
                ) {
                    return self.unsupported(
                        Some(span),
                        "a bound beside `Clone` and `Copy` a trait of the crate's declares on a closure generic code holds as a function, where the call hands no witness of it, as the bound of a type parameter generic code takes an iterator of a closure for",
                    );
                }
                let owned = if *owning {
                    vec![param.clone()]
                } else {
                    Vec::new()
                };
                let taken = Taken {
                    located: *located,
                    callables: *callables,
                    owning: &owned,
                    programs: &[],
                    instantiation: None,
                };
                self.proof_witness(&member.bound, found, &taken, span)
            }
            MemberHeld::Viewed(forwarded) => {
                let Type::Parameter(param) = &member.bound.self_ty else {
                    self.error(span, UNPROVED);
                    return None;
                };
                let Some(crossed) = iterated_param(iterated, param) else {
                    self.error(span, UNPROVED);
                    return None;
                };
                let caller = self.witness_type(found, span)?;
                self.forwarded_view_witness(
                    iterated,
                    (&crossed.view, forwarded),
                    (&caller, Some(found)),
                    handed,
                    span,
                )
            }
            MemberHeld::Nested => self.unsupported(
                Some(span),
                "a bound a trait of the crate's declares on a type holding a closure or an iterator of closures inside another, where the call hands no witness of it, as the bound of a type parameter generic code takes an iterator of a closure for",
            ),
        }
    }

    /// The view's witness of `on`, a bound of the view the call hands no witness of, by `proof`,
    /// its proof at the caller's types: written as a bound of the callee's the call does not hand
    /// is, its forwarder instantiated at what `proof` carries of its members and objects.
    pub(super) fn view_bound_witness(
        &self,
        handing: Handing<'_>,
        on: &TraitRef,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let caller = self.witness_type(proof, span)?;
        let forwarded = self.forwarded_at(on, &handing.forwarded.callee, 0, span)?;
        self.forwarded_view_witness(
            handing.iterated,
            (handing.view, &forwarded),
            (&caller, Some(proof)),
            handing.handed,
            span,
        )
    }
}
