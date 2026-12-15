//! The impls of a trait object that only holds its value, of a trait of the standard library's
//! whose methods take the value by value: an operator, `Termination`, `IntoIterator` and
//! `SliceIndex`. Generic code is handed the runtime's `HoldingObject` impl, generic at the object
//! and the types the trait names, and Rust never calls it. The object is the runtime's `DynAuto`
//! of an object of the trait itself, and a trait object of the crate's whose trait has the trait
//! as a supertrait, held (`Inherited::Held`).

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Ty, Type};

use super::shape::{
    Inherited, ObjectMember, ObjectShape, ObjectSupertrait, declaring, fixing, inherited_object,
};
use super::standard_kinds::Standard;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// What the runtime's impl of a trait whose object only holds its value is generic at beside the
/// object: what the trait takes, an operator's right side or what an index indexes, and the
/// types its object fixes.
pub(crate) struct HeldTypes {
    pub(crate) argument: Option<Type>,
    pub(crate) output: Option<Type>,
    pub(crate) item: Option<Type>,
    pub(crate) into_iter: Option<Type>,
}

impl HeldTypes {
    /// Of an object of the trait itself, which fixes each.
    pub(crate) fn of_object(object: &TraitObject) -> HeldTypes {
        let fixed = |name: StdAssociatedType| {
            object
                .associated
                .iter()
                .find(|(id, _)| *id == AssociatedTypeId::Std(name))
                .map(|(_, ty)| ty.clone())
        };
        HeldTypes {
            argument: object.types().next().cloned(),
            output: fixed(StdAssociatedType::Output),
            item: fixed(StdAssociatedType::Item),
            into_iter: fixed(StdAssociatedType::IntoIter),
        }
    }

    /// What an `IntoIterator` of them makes, with the impl of `Iterator` it is stepped by.
    fn iterator(&self) -> Option<MadeBound> {
        Some(MadeBound {
            bound: TraitRef {
                trait_id: TraitId::Std(StdTrait::Iterator),
                self_ty: self.into_iter.clone()?,
                arguments: Vec::new(),
            },
            item: Some(self.item.clone()?),
        })
    }
}

/// The bound of what a supertrait of the standard library's makes by its own associated type: the
/// `Iterator` an `IntoIterator` makes, with its items, or the `Hasher` a `BuildHasher` does.
pub(crate) struct MadeBound {
    pub(crate) bound: TraitRef,
    pub(crate) item: Option<Type>,
}

/// An `IntoIterator` or a `BuildHasher` supertrait of a trait object's trait, or of a supertrait
/// of the crate's it reaches: the object's witness is generic at the impl what it makes has.
pub(crate) struct ReachedMaker {
    /// The name of that generic.
    pub(crate) generic: String,
    /// What it makes, at the types of the object it is reached for.
    pub(crate) made: MadeBound,
}

/// The name of the generic of an object's witness that is the impl of what the supertrait at
/// `bound` of `declaring`, a trait of the crate's, makes.
pub(crate) fn made_generic(declaring: &str, bound: &str) -> String {
    format!("ObjectMade_{declaring}_{bound}")
}

/// The `Hasher` a `BuildHasher` supertrait whose runtime's object is `object` makes.
pub(super) fn made_hasher(object: &TraitObject) -> Option<MadeBound> {
    let (_, hasher) = object
        .associated
        .iter()
        .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Hasher))?;
    Some(MadeBound {
        bound: TraitRef {
            trait_id: TraitId::Std(StdTrait::Hasher),
            self_ty: hasher.clone(),
            arguments: Vec::new(),
        },
        item: None,
    })
}

/// What `supertrait`, one of `shape`'s trait, has as its associated type `name` at the types
/// `object` fixes: what the trait binds it to, or the object's own where it is left open.
pub(super) fn supertrait_gives(
    shape: &ObjectShape<'_>,
    supertrait: &ObjectSupertrait,
    name: StdAssociatedType,
    object: &TraitObject,
) -> Option<Type> {
    match supertrait_binds(shape, supertrait, name) {
        Some(bound) => Some(fixing(bound, shape, object)),
        None => shape
            .associated
            .iter()
            .find(|member| member.id == ObjectMember::Associated(AssociatedTypeId::Std(name)))
            .and_then(|member| member.fixed(object)),
    }
}

/// What `shape`'s trait binds the associated type `name` of `supertrait`, one of its own, to.
pub(super) fn supertrait_binds<'shape>(
    shape: &'shape ObjectShape<'_>,
    supertrait: &ObjectSupertrait,
    name: StdAssociatedType,
) -> Option<&'shape Type> {
    let projection = Type::Projection {
        trait_ref: Box::new(declaring(&supertrait.trait_ref)),
        associated: AssociatedTypeId::Std(name),
    };
    shape
        .bound
        .iter()
        .find(|equality| equality.projection == projection)
        .map(|equality| &equality.value)
}

impl SwiftCodegen<'_> {
    /// What `held`, a supertrait of `shape`'s trait its object holds, names at the types `object`
    /// fixes: each type the trait binds, at those, and each it leaves open, the object's.
    pub(crate) fn held_types(
        &self,
        shape: &ObjectShape<'_>,
        held: &ObjectSupertrait,
        object: &TraitObject,
    ) -> Option<HeldTypes> {
        let fixed = |ty: &Type| fixing(ty, shape, object);
        let named = |name: StdAssociatedType| supertrait_gives(shape, held, name, object);
        Some(HeldTypes {
            argument: held.trait_ref.types().next().map(fixed),
            output: named(StdAssociatedType::Output),
            item: named(StdAssociatedType::Item),
            into_iter: named(StdAssociatedType::IntoIter),
        })
    }

    /// Each `IntoIterator` and `BuildHasher` supertrait of `shape`'s trait, and of each supertrait
    /// of the crate's it reaches, once each, at the types `object`, its object, fixes.
    pub(crate) fn reached_makers(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<ReachedMaker>> {
        let mut reached = Vec::new();
        self.reach_makers(shape, object, place, &mut vec![shape.symbol], &mut reached)?;
        Some(reached)
    }

    fn reach_makers(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        place: SpanId,
        seen: &mut Vec<SymbolId>,
        reached: &mut Vec<ReachedMaker>,
    ) -> Option<()> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let maker = |supertrait: &ObjectSupertrait, made: Option<MadeBound>| {
            let Some(made) = made else {
                self.error(
                    place,
                    "rydshift: a trait object without the type it binds its trait's associated type to",
                );
                return None;
            };
            Some(ReachedMaker {
                generic: made_generic(&self.object_trait_name(shape.symbol)?, &supertrait.witness),
                made,
            })
        };
        for supertrait in &shape.supertraits {
            match supertrait.inherited {
                Inherited::Held
                    if supertrait.trait_id() == TraitId::Std(StdTrait::IntoIterator) =>
                {
                    let types = self.held_types(shape, supertrait, object)?;
                    reached.push(maker(supertrait, types.iterator())?);
                }
                Inherited::Standard(Standard::BuildHasher) => {
                    let object = self.standard_supertrait_object(shape, supertrait, object);
                    reached.push(maker(supertrait, made_hasher(&object))?);
                }
                Inherited::User(symbol) | Inherited::Viewed(symbol) if !seen.contains(&symbol) => {
                    seen.push(symbol);
                    let inherited_shape = self.object_shape_at(symbol, Some(place))?;
                    let inherited = inherited_object(
                        shape,
                        object,
                        &inherited_shape,
                        &supertrait.trait_ref,
                        &trait_item.generics.projections,
                        &self.context.index.trait_item(symbol)?.generics.projections,
                    );
                    self.reach_makers(&inherited_shape, &inherited, place, seen, reached)?;
                }
                Inherited::Held
                | Inherited::User(_)
                | Inherited::Viewed(_)
                | Inherited::Any
                | Inherited::Iterator
                | Inherited::Error
                | Inherited::Standard(_) => {}
            }
        }
        Some(())
    }

    /// The runtime's impl of `asked`, a trait whose object only holds its value, for the object
    /// `value` is the type of, at `types`; `iterated` is the impl of `Iterator` of what an
    /// `IntoIterator` makes.
    pub(crate) fn holding_witness(
        &self,
        asked: StdTrait,
        value: SwiftType,
        types: &HeldTypes,
        iterated: Option<SwiftType>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let missing = || {
            self.error(
                span,
                "rydshift: a trait object without the type it binds its trait's associated type to",
            );
            None
        };
        let swift = |ty: &Option<Type>| match ty {
            Some(ty) => self.swift_type(ty, Some(span)),
            None => missing(),
        };
        let lent = |ty: &Option<Type>| {
            ty.as_ref().map(|ty| Type::Reference {
                mutable: true,
                pointee: Ty::new(ty.clone()),
            })
        };
        let (name, arguments) = match asked {
            StdTrait::Binary(_) | StdTrait::Unary(_) => {
                let Some(name) = crate::witnesses::operators::operator_name(TraitId::Std(asked))
                else {
                    self.error(
                        span,
                        "rydshift: an operator's object of an operator no trait overloads",
                    );
                    return None;
                };
                let mut arguments = vec![value];
                if let StdTrait::Binary(_) = asked {
                    let Some(rhs) = &types.argument else {
                        self.error(
                            span,
                            "rydshift: an operator's object without what it takes on its right",
                        );
                        return None;
                    };
                    arguments.push(self.swift_type(rhs, Some(span))?);
                }
                arguments.push(swift(&types.output)?);
                (name, arguments)
            }
            StdTrait::Termination => ("Termination".to_owned(), vec![value]),
            StdTrait::IntoIterator => {
                let Some(iterated) = iterated else {
                    self.error(
                        span,
                        "rydshift: a trait object's vtable proof without the impl of a bound of its associated type",
                    );
                    return None;
                };
                (
                    "IntoIterator".to_owned(),
                    vec![
                        value,
                        swift(&types.item)?,
                        swift(&types.into_iter)?,
                        iterated,
                    ],
                )
            }
            StdTrait::SliceIndex => (
                "SliceIndex".to_owned(),
                vec![
                    value,
                    swift(&types.argument)?,
                    swift(&lent(&types.argument))?,
                    swift(&types.output)?,
                    swift(&lent(&types.output))?,
                ],
            ),
            StdTrait::Fmt(_)
            | StdTrait::Wake
            | StdTrait::LocalWake
            | StdTrait::Descriptor(_)
            | StdTrait::Clone
            | StdTrait::Copy
            | StdTrait::PartialEq
            | StdTrait::Eq
            | StdTrait::PartialOrd
            | StdTrait::Ord
            | StdTrait::Hash
            | StdTrait::Hasher
            | StdTrait::FmtWrite
            | StdTrait::IoWrite
            | StdTrait::IoRead
            | StdTrait::BufRead
            | StdTrait::Seek
            | StdTrait::BuildHasher
            | StdTrait::Default
            | StdTrait::StructuralPartialEq
            | StdTrait::TrivialClone
            | StdTrait::Iterator
            | StdTrait::Freeze
            | StdTrait::Tuple
            | StdTrait::FusedIterator
            | StdTrait::TrustedLen
            | StdTrait::Sized
            | StdTrait::MetaSized
            | StdTrait::Assign(_)
            | StdTrait::Deref
            | StdTrait::DerefMut
            | StdTrait::Index
            | StdTrait::IndexMut
            | StdTrait::From
            | StdTrait::FromStr
            | StdTrait::TryFrom
            | StdTrait::Into
            | StdTrait::TryInto
            | StdTrait::FromIterator
            | StdTrait::Drop
            | StdTrait::Future
            | StdTrait::Try
            | StdTrait::FromResidual
            | StdTrait::Residual
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Error
            | StdTrait::Destruct
            | StdTrait::Send
            | StdTrait::Sync
            | StdTrait::UnwindSafe
            | StdTrait::RefUnwindSafe
            | StdTrait::Unpin
            | StdTrait::ConstParamTy
            | StdTrait::DerefPure
            | StdTrait::Any
            | StdTrait::View(_)
            | StdTrait::ToString
            | StdTrait::ToOwned
            | StdTrait::DoubleEndedIterator
            | StdTrait::ExactSizeIterator
            | StdTrait::Sum
            | StdTrait::Product
            | StdTrait::Extend
            | StdTrait::RangeBounds
            | StdTrait::AtomicPrimitive => {
                self.error(
                    span,
                    "rydshift: the impl of a trait object that only holds its value, of a trait whose methods reach into it",
                );
                return None;
            }
        };
        Some(
            Runtime::HoldingObject
                .ty(Vec::new())
                .member(&name, arguments),
        )
    }

    /// The impl of `made` that `proof`, a trait object's vtable proof, carries.
    pub(crate) fn made_witness(
        &self,
        proof: &Proof,
        made: &MadeBound,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(proved) = proof
            .nested
            .iter()
            .find(|nested| nested.trait_ref == made.bound)
        else {
            self.error(
                span,
                "rydshift: a trait object's vtable proof without the impl of a bound of its associated type",
            );
            return None;
        };
        self.witness_type(proved, span)
    }

    /// The runtime's impl of `asked`, a held supertrait of the trait of `object`, an object of
    /// `owner`'s trait whose vtable proof `proof` reaches it at `steps`: generic at the object.
    pub(crate) fn held_object_witness(
        &self,
        owner: SymbolId,
        object: &TraitObject,
        steps: &[SupertraitStep],
        asked: StdTrait,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (declaring, reached) = self.declaring_object(owner, object, steps, span)?;
        let Some(held) = declaring.supertraits.iter().find(|supertrait| {
            matches!(supertrait.inherited, Inherited::Held)
                && supertrait.trait_id() == TraitId::Std(asked)
                && steps.last() == Some(&supertrait.step)
        }) else {
            self.error(span, "rydshift: a supertrait a trait object does not hold");
            return None;
        };
        let types = self.held_types(&declaring, held, &reached)?;
        let iterated = if asked == StdTrait::IntoIterator {
            let Some(made) = types.iterator() else {
                self.error(
                    span,
                    "rydshift: a trait object without the type it binds its trait's associated type to",
                );
                return None;
            };
            Some(self.made_witness(proof, &made, span)?)
        } else {
            None
        };
        let value = self.object_type_of(object, Some(span))?;
        self.holding_witness(asked, value, &types, iterated, span)
    }

    /// The shape of the trait of the crate's that declares the last of `steps`, the supertraits
    /// through which an object of `owner`'s trait, `object`, reaches it, and the object of that
    /// trait at the types `object` fixes.
    fn declaring_object(
        &self,
        owner: SymbolId,
        object: &TraitObject,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<(ObjectShape<'_>, TraitObject)> {
        let mut shape = self.object_shape_at(owner, Some(span))?;
        let mut reached = object.clone();
        for step in steps.split_last().map_or(&[][..], |(_, before)| before) {
            let TraitId::User(symbol) = step.trait_id else {
                self.error(span, "rydshift: a supertrait a trait object does not hold");
                return None;
            };
            let Some(supertrait) = shape
                .supertraits
                .iter()
                .find(|supertrait| supertrait.step == *step)
            else {
                self.error(span, "rydshift: a supertrait a trait object does not hold");
                return None;
            };
            let inherited_shape = self.object_shape_at(symbol, Some(span))?;
            let inherited = inherited_object(
                &shape,
                &reached,
                &inherited_shape,
                &supertrait.trait_ref,
                &self
                    .context
                    .index
                    .trait_item(shape.symbol)?
                    .generics
                    .projections,
                &self.context.index.trait_item(symbol)?.generics.projections,
            );
            shape = inherited_shape;
            reached = inherited;
        }
        Some((shape, reached))
    }
}
