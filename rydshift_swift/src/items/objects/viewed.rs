//! A trait object of the crate's whose trait has a supertrait of the standard library's that the
//! runtime has an object of: the object protocol gives the runtime's object of that supertrait,
//! made of the value the object was made of by the impl of the supertrait the value's impl stands
//! on. The object's namespace declares a view of each, and the runtime's `Viewed` witness of a view
//! hands every call to the impl the runtime's object has, which is the object's impl of the
//! supertrait: a call through the object, generic code bound by the supertrait, and formatting
//! by it reach the value's own impl. An upcast to the supertrait's object is that object.

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject};

use super::holding::{made_hasher, supertrait_binds, supertrait_gives};
use super::shape::inherited_object;
use super::shape::{Inherited, ObjectShape, ObjectSupertrait, fixing};
use super::standard_kinds::Standard;
use super::vtable_witness::view_witness;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::{Arithmetic, Runtime, Viewed};
use crate::swift::Type as SwiftType;
use crate::witnesses::operators::assign_name;

/// The runtime's witness that views an object as each trait of the standard library's a viewed
/// supertrait has an impl of.
const VIEWED: [(StdTrait, Viewed); 26] = [
    (StdTrait::Fmt(FmtTrait::Octal), Viewed::Octal),
    (StdTrait::Fmt(FmtTrait::LowerHex), Viewed::LowerHex),
    (StdTrait::Fmt(FmtTrait::UpperHex), Viewed::UpperHex),
    (StdTrait::Fmt(FmtTrait::Binary), Viewed::Binary),
    (StdTrait::Fmt(FmtTrait::LowerExp), Viewed::LowerExp),
    (StdTrait::Fmt(FmtTrait::UpperExp), Viewed::UpperExp),
    (StdTrait::Fmt(FmtTrait::Pointer), Viewed::Pointer),
    (StdTrait::PartialEq, Viewed::PartialEq),
    (StdTrait::PartialOrd, Viewed::PartialOrd),
    (StdTrait::View(ViewTrait::AsRef), Viewed::AsRef),
    (StdTrait::View(ViewTrait::Borrow), Viewed::Borrow),
    (StdTrait::View(ViewTrait::AsMut), Viewed::AsMut),
    (StdTrait::View(ViewTrait::BorrowMut), Viewed::BorrowMut),
    (StdTrait::Deref, Viewed::Deref),
    (StdTrait::DerefMut, Viewed::DerefMut),
    (StdTrait::ToString, Viewed::ToString),
    (StdTrait::Hasher, Viewed::Hasher),
    (StdTrait::BuildHasher, Viewed::BuildHasher),
    (StdTrait::IoWrite, Viewed::IoWrite),
    (StdTrait::IoRead, Viewed::IoRead),
    (StdTrait::BufRead, Viewed::IoBufRead),
    (StdTrait::Seek, Viewed::IoSeek),
    (StdTrait::FmtWrite, Viewed::FmtWrite),
    (StdTrait::Index, Viewed::Index),
    (StdTrait::IndexMut, Viewed::IndexMut),
    (StdTrait::Future, Viewed::Future),
];

/// The associated type the runtime's object of a viewed supertrait names.
fn viewed_member(trait_id: TraitId) -> Option<StdAssociatedType> {
    if let TraitId::Std(StdTrait::Deref | StdTrait::DerefMut) = trait_id {
        Some(StdAssociatedType::Target)
    } else if let TraitId::Std(StdTrait::Index | StdTrait::IndexMut | StdTrait::Future) = trait_id {
        Some(StdAssociatedType::Output)
    } else if trait_id == TraitId::Std(StdTrait::BuildHasher) {
        Some(StdAssociatedType::Hasher)
    } else {
        None
    }
}

/// The runtime's viewed witness of `asked`, where it has one.
fn viewed_of(asked: StdTrait) -> Option<Viewed> {
    if let StdTrait::Assign(op) = asked {
        return Arithmetic::of(op).map(Viewed::Assign);
    }
    VIEWED
        .iter()
        .find(|(trait_id, _)| *trait_id == asked)
        .map(|(_, viewed)| *viewed)
}

/// The object protocol's requirement that gives the runtime's object of the supertrait the trait
/// `trait_name` has as its bound `witness`.
pub(super) fn viewed_requirement(trait_name: &str, witness: &str) -> String {
    format!("{trait_name}_viewed{witness}")
}

/// The namespace's view of the same.
pub(super) fn view_name(trait_name: &str, witness: &str) -> String {
    format!("View_{trait_name}_{witness}")
}

/// How a trait object writes the runtime's object of a supertrait of the standard library's
/// whose types name a parameter the trait takes as a function (`declaration/erased.rs`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ViewForm {
    /// At the types the object fixes, as generic code bound by the supertrait at those types, a
    /// call of its methods and an upcast to its object take it.
    Fixed,
    /// As the trait's protocol writes it, which the object's witness of the trait gives.
    Erased,
}

/// A supertrait of the standard library's a trait object views the value it was made of as,
/// which its trait has directly or through supertraits of the crate's.
pub(super) struct ReachedStandard {
    /// The supertraits of the crate's the object's trait reaches the declaring trait through, the
    /// declaring trait last, where it is not the object's own.
    pub(super) path: Vec<SupertraitStep>,
    /// The trait that has it, and its name.
    pub(super) declaring: SymbolId,
    pub(super) trait_name: String,
    /// The bound it is among the declaring trait's bounds.
    pub(super) witness: String,
    pub(super) standard: Standard,
    /// The step to it from the declaring trait.
    pub(super) step: SupertraitStep,
    /// The runtime's object of it, at the types of the object it was reached from.
    pub(super) object: TraitObject,
    /// The same as the declaring trait's protocol writes it, where it names a parameter that
    /// trait takes as a function.
    pub(super) erased: Option<TraitObject>,
}

impl ReachedStandard {
    pub(super) fn requirement(&self, form: ViewForm) -> String {
        viewed_requirement(&self.trait_name, &self.form_witness(form))
    }

    pub(super) fn view(&self, form: ViewForm) -> String {
        view_name(&self.trait_name, &self.form_witness(form))
    }

    /// The bound the requirement and the view of `form` are named for: the erased form's apart
    /// where it differs.
    fn form_witness(&self, form: ViewForm) -> String {
        match (form, &self.erased) {
            (ViewForm::Erased, Some(_)) => erased_witness(&self.witness),
            (ViewForm::Erased | ViewForm::Fixed, _) => self.witness.clone(),
        }
    }

    /// The generic of each conformer that is the value's impl of the `PartialEq` a `PartialOrd`
    /// supertrait stands on, which the impl of the supertrait does not name.
    pub(super) fn implied_equality(&self) -> String {
        format!("ObjectImpliedEq_{}_{}", self.trait_name, self.witness)
    }
}

/// The bound a requirement or a view of the erased form is named for, of the bound `witness`.
pub(super) fn erased_witness(witness: &str) -> String {
    format!("Erased{witness}")
}

impl SwiftCodegen<'_> {
    /// The runtime's object of `supertrait`, one `shape`'s trait has, as the trait's protocol
    /// writes it at `object`: each type fixed but a parameter the trait takes as a function, which
    /// `in_trait_scope` writes. None where it names no such parameter, as it is then the object
    /// at the types the object fixes.
    pub(super) fn erased_supertrait_object(
        &self,
        shape: &ObjectShape<'_>,
        supertrait: &ObjectSupertrait,
        object: &TraitObject,
    ) -> Option<TraitObject> {
        let fixed = self.standard_supertrait_object(shape, supertrait, object);
        // What the trait binds a supertrait's type to is what its protocol writes.
        let associated = fixed
            .associated
            .iter()
            .map(|(id, ty)| {
                let bound = viewed_member(supertrait.trait_ref.trait_id)
                    .and_then(|name| supertrait_binds(shape, supertrait, name));
                let erased = bound.map_or_else(
                    || ty.clone(),
                    |bound| self.object_fixed(shape, bound, object),
                );
                (id.clone(), erased)
            })
            .collect();
        let erased = TraitObject {
            trait_id: fixed.trait_id,
            arguments: supertrait
                .trait_ref
                .arguments
                .iter()
                .map(|argument| {
                    argument.map_type(|argument| self.object_fixed(shape, argument, object))
                })
                .collect(),
            associated,
        };
        (erased != fixed).then_some(erased)
    }

    /// The Swift type of the runtime's object `reached` is in `form`: the erased one written as
    /// the declaring trait's protocol writes it.
    pub(super) fn reached_object_type(
        &self,
        reached: &ReachedStandard,
        form: ViewForm,
        place: SpanId,
    ) -> Option<SwiftType> {
        match (form, &reached.erased) {
            (ViewForm::Erased, Some(erased)) => {
                let declaring = self.object_shape_at(reached.declaring, Some(place))?;
                self.in_trait_scope(&declaring, || {
                    self.standard_object_type(reached.standard, erased, Some(place))
                })
            }
            (ViewForm::Erased | ViewForm::Fixed, _) => {
                self.standard_object_type(reached.standard, &reached.object, Some(place))
            }
        }
    }

    /// The runtime's object of `supertrait`, one `shape`'s trait has, at the types `object`, an
    /// object of the trait, fixes.
    pub(super) fn standard_supertrait_object(
        &self,
        shape: &ObjectShape<'_>,
        supertrait: &ObjectSupertrait,
        object: &TraitObject,
    ) -> TraitObject {
        let associated = viewed_member(supertrait.trait_ref.trait_id)
            .and_then(|name| {
                let given = supertrait_gives(shape, supertrait, name, object)?;
                Some((AssociatedTypeId::Std(name), given))
            })
            .into_iter()
            .collect();
        TraitObject {
            trait_id: supertrait.trait_ref.trait_id,
            arguments: supertrait
                .trait_ref
                .arguments
                .iter()
                .map(|argument| argument.map_type(|argument| fixing(argument, shape, object)))
                .collect(),
            associated,
        }
    }

    /// Each supertrait of the standard library's `shape`'s trait views the value as, directly or
    /// through supertraits of the crate's, at the types `object`, an object of the trait, fixes,
    /// once each.
    pub(super) fn reached_standards(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<ReachedStandard>> {
        let mut reached = Vec::new();
        self.reach_standards(shape, object, place, &[], &mut reached)?;
        Some(reached)
    }

    fn reach_standards(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        place: SpanId,
        path: &[SupertraitStep],
        reached: &mut Vec<ReachedStandard>,
    ) -> Option<()> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let trait_name = self.object_trait_name(shape.symbol)?;
        for supertrait in &shape.supertraits {
            match supertrait.inherited {
                Inherited::Standard(standard) => {
                    if reached.iter().any(|seen| {
                        seen.declaring == shape.symbol && seen.witness == supertrait.witness
                    }) {
                        continue;
                    }
                    reached.push(ReachedStandard {
                        path: path.to_vec(),
                        declaring: shape.symbol,
                        trait_name: trait_name.clone(),
                        witness: supertrait.witness.clone(),
                        standard,
                        step: supertrait.step,
                        object: self.standard_supertrait_object(shape, supertrait, object),
                        erased: self.erased_supertrait_object(shape, supertrait, object),
                    });
                }
                Inherited::User(symbol) => {
                    let inherited_shape = self.object_shape_at(symbol, Some(place))?;
                    let inherited_trait = self.context.index.trait_item(symbol)?;
                    let inherited = inherited_object(
                        shape,
                        object,
                        &inherited_shape,
                        &supertrait.trait_ref,
                        &trait_item.generics.projections,
                        &inherited_trait.generics.projections,
                    );
                    let mut stepped = path.to_vec();
                    stepped.push(supertrait.step);
                    self.reach_standards(&inherited_shape, &inherited, place, &stepped, reached)?;
                }
                // One the object views the value as has its views in its own object.
                Inherited::Any
                | Inherited::Iterator
                | Inherited::Error
                | Inherited::Held
                | Inherited::Viewed(_) => {}
            }
        }
        Some(())
    }

    /// The impl the runtime's object of `standard`, of the Swift type `object`, has of `asked`:
    /// its trait, or a supertrait it stands on. `hashing` is the impl the hasher of a `BuildHasher`
    /// has.
    pub(super) fn standard_inner_witness(
        &self,
        standard: Standard,
        asked: StdTrait,
        object: SwiftType,
        hashing: Option<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let member = match standard {
            Standard::Format(format) => {
                (asked == StdTrait::Fmt(format)).then(|| Standard::format_witness(format))
            }
            Standard::View(view) => {
                if let StdTrait::View(asked_view) = asked
                    && (view == asked_view
                        || (view == ViewTrait::BorrowMut && asked_view == ViewTrait::Borrow))
                {
                    Some(view_witness(asked_view))
                } else {
                    None
                }
            }
            Standard::PartialEq
            | Standard::PartialOrd
            | Standard::Deref
            | Standard::DerefMut
            | Standard::Index
            | Standard::IndexMut => standard.own_witness(asked),
            Standard::Assign(op) => {
                let Some(member) = assign_name(op).filter(|_| asked == StdTrait::Assign(op)) else {
                    self.error(
                        span,
                        "rydshift: a trait object's view of a supertrait of the standard library's asked for an impl it does not have",
                    );
                    return None;
                };
                return Some(object.member(&member, Vec::new()));
            }
            // The runtime's future polls itself.
            Standard::Future => {
                let SwiftType::Named { arguments, .. } = object else {
                    self.error(span, "rydshift: a future's object of no runtime future");
                    return None;
                };
                return Some(Runtime::Polled.ty(arguments));
            }
            Standard::ToString => (asked == StdTrait::ToString).then_some("ToString"),
            Standard::Hasher => (asked == StdTrait::Hasher).then_some("Hasher"),
            Standard::IoWrite => (asked == StdTrait::IoWrite).then_some("Write"),
            Standard::FmtWrite => (asked == StdTrait::FmtWrite).then_some("Write"),
            Standard::IoRead => (asked == StdTrait::IoRead).then_some("Read"),
            Standard::BufRead => {
                if asked == StdTrait::BufRead {
                    Some("BufRead")
                } else {
                    (asked == StdTrait::IoRead).then_some("Read")
                }
            }
            Standard::Seek => (asked == StdTrait::Seek).then_some("Seek"),
            Standard::BuildHasher if let Some(hashing) = hashing => {
                return Some(object.member("BuildHasher", vec![hashing]));
            }
            Standard::Error | Standard::BuildHasher | Standard::Any | Standard::Auto => None,
        };
        let Some(member) = member else {
            self.error(
                span,
                "rydshift: a trait object's view of a supertrait of the standard library's asked for an impl it does not have",
            );
            return None;
        };
        Some(object.member(member, Vec::new()))
    }

    /// The runtime's witness of `asked` of an object of `owner`'s trait, `object`, which views
    /// the value it was made of as `reached`, in `form`, through `view`.
    pub(super) fn viewed_witness(
        &self,
        reached: &ReachedStandard,
        asked: StdTrait,
        (view, form): (SwiftType, ViewForm),
        hashing: Option<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(viewed) = viewed_of(asked) else {
            self.error(
                span,
                "rydshift: a trait object's view of a supertrait of the standard library's asked for an impl it does not have",
            );
            return None;
        };
        let object = self.reached_object_type(reached, form, span)?;
        let inner = self.standard_inner_witness(reached.standard, asked, object, hashing, span)?;
        Some(Runtime::Viewed(viewed).ty(vec![view, inner]))
    }

    /// The witness of `asked` for an object of `owner`'s trait, `object`, whose vtable reaches it
    /// at `steps` through the first supertrait of the standard library's there, which the object
    /// views the value as: none where that supertrait is not one it views.
    pub(super) fn viewed_object_witness(
        &self,
        owner: SymbolId,
        object: &TraitObject,
        steps: &[SupertraitStep],
        asked: StdTrait,
        proof: &Proof,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Some(position) = steps
            .iter()
            .position(|step| matches!(step.trait_id, TraitId::Std(_)))
        else {
            return Some(None);
        };
        let declaring = match position
            .checked_sub(1)
            .and_then(|before| steps.get(before))
            .map(|step| step.trait_id)
        {
            Some(TraitId::User(symbol)) => symbol,
            Some(TraitId::Std(_)) => return Some(None),
            None => owner,
        };
        let shape = self.object_shape_at(owner, Some(span))?;
        let reached = self.reached_standards(&shape, object, span)?;
        let Some(entry) = reached.iter().find(|entry| {
            entry.declaring == declaring && Some(entry.step) == steps.get(position).copied()
        }) else {
            return Some(None);
        };
        let hashing = match made_hasher(&entry.object) {
            Some(made) => Some(self.made_witness(proof, &made, span)?),
            None => None,
        };
        let view = self.object_namespace_type(owner, Some(span))?.member(
            &entry.view(ViewForm::Fixed),
            self.object_arguments(&shape, object, Some(span))?,
        );
        Some(Some(self.viewed_witness(
            entry,
            asked,
            (view, ViewForm::Fixed),
            hashing,
            span,
        )?))
    }
}

impl Lowering<'_, '_> {
    /// The value's impl of the `PartialEq` each `PartialOrd` supertrait of an object of `symbol`,
    /// `object`, stands on, by `proof`, the impl the object is made of: what its conformer is
    /// generic at after that impl.
    pub(super) fn implied_equalities(
        &self,
        symbol: SymbolId,
        proof: &Proof,
        object: &TraitObject,
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let shape = self.module.object_shape_at(symbol, Some(span))?;
        let mut witnesses = Vec::new();
        for reached in self.module.reached_standards(&shape, object, span)? {
            if reached.standard != Standard::PartialOrd {
                continue;
            }
            let mut stepped = proof.clone();
            for step in &reached.path {
                stepped = self.supertrait_proof(&stepped, *step, span)?;
            }
            let order = self.supertrait_proof(&stepped, reached.step, span)?;
            let equality = self.supertrait_proof(
                &order,
                SupertraitStep::only(TraitId::Std(StdTrait::PartialEq)),
                span,
            )?;
            witnesses.push(self.module.witness_type(&equality, span)?);
        }
        Some(witnesses)
    }
}
