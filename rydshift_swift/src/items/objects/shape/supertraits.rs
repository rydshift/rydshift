//! The supertraits a trait object holds: its formatting, the objects of its supertraits of the
//! crate's, `Any`, `Iterator` and `Error` of the standard library's, and the runtime's object of
//! each other supertrait of the standard library's it views the value as (`viewed.rs`).

use rydshift_ir::call::TraitId;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::generics::{GenericParam, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::callables::{ObjectCallable, object_callable};
use super::super::standard_kinds::Standard;
use super::{
    Formatted, Inherited, ObjectAssociated, ObjectMember, ObjectSupertrait, ShapeRefusal, is_self,
};
use crate::SwiftCodegen;
use crate::types::substituted::substituted_arguments;
use crate::witnesses::associated::bound_member;

/// What a trait object holds of its trait's supertraits.
pub(super) struct HeldSupertraits {
    pub(super) supertraits: Vec<ObjectSupertrait>,
    /// The supertraits of the crate's the object's protocol refines, directly or through another.
    pub(super) refined: Vec<TraitRef>,
    /// The supertraits whose impl the object's witness names: those of the crate's whose own
    /// object has a witness.
    pub(super) witnessed: Vec<TraitRef>,
    /// The supertraits of the function traits, whose function the object holds.
    pub(super) callables: Vec<ObjectCallable>,
    pub(super) formats: Vec<Formatted>,
    /// Whether `Error` is a supertrait, directly or through one of the crate's.
    pub(super) errors: bool,
}

/// An associated type of a supertrait of the standard library's that a trait object names: the
/// item of an `Iterator`, what a `Deref` dereferences to.
struct StdMember {
    kind: StdAssociatedType,
    name: &'static str,
    /// What the name is prefixed with until it is apart from the trait's own types.
    prefix: &'static str,
    needs_drop: bool,
    /// The members of the supertrait's impl that reach it.
    through: &'static [&'static str],
}

impl StdMember {
    /// What `trait_item` binds it to of `supertrait`, where it does.
    fn bound(&self, trait_item: &Trait, supertrait: &TraitRef) -> Option<Type> {
        let projection = Type::Projection {
            trait_ref: Box::new(supertrait.clone()),
            associated: AssociatedTypeId::Std(self.kind),
        };
        trait_item
            .generics
            .projections
            .iter()
            .find(|equality| equality.projection == projection)
            .map(|equality| equality.value.clone())
    }

    /// Adds it to `associated` once, of `supertrait`, the bound of `trait_item` at `index`, with
    /// what the trait binds it to where it does.
    fn add(
        &self,
        associated: &mut Vec<ObjectAssociated>,
        trait_item: &Trait,
        supertrait: &TraitRef,
        index: usize,
    ) {
        let id = AssociatedTypeId::Std(self.kind);
        if associated
            .iter()
            .any(|member| member.id == ObjectMember::Associated(id.clone()))
        {
            return;
        }
        let mut name = self.name.to_owned();
        while associated.iter().any(|member| member.name == name) {
            name.insert_str(0, self.prefix);
        }
        let bound = self.bound(trait_item, supertrait);
        associated.push(ObjectAssociated {
            id: ObjectMember::Associated(id),
            name,
            needs_drop: self.needs_drop,
            witness_path: std::iter::once(bound_member(index))
                .chain(self.through.iter().map(|member| (*member).to_owned()))
                .collect(),
            bound,
        });
    }
}

/// Adds to `associated` each associated type the object of `supertrait` names, `inherited`, where
/// `supertrait` is the bound of `trait_item` at `index` by `inherited_trait`: an object of the
/// trait fixes it too, and its protocol declares it again under the name the refined one gives it.
fn add_inherited(
    associated: &mut Vec<ObjectAssociated>,
    trait_item: &Trait,
    supertrait: &TraitRef,
    (inherited_trait, inherited): (&Trait, &[ObjectAssociated]),
    index: usize,
) {
    for member in inherited {
        let ObjectMember::Associated(id) = &member.id else {
            continue;
        };
        if associated.iter().any(|known| known.id == member.id) {
            continue;
        }
        let bound = trait_item
            .generics
            .projections
            .iter()
            .find(|equality| {
                matches!(
                    &equality.projection,
                    Type::Projection { trait_ref, associated: fixed }
                        if fixed == id && is_self(&trait_ref.self_ty)
                )
            })
            .map(|equality| equality.value.clone())
            .or_else(|| {
                let bound = member.bound.as_ref()?;
                Some(at_arguments(bound, inherited_trait, supertrait))
            });
        let mut name = member.name.clone();
        while associated.iter().any(|known| known.name == name) {
            name.insert_str(0, "Inherited");
        }
        associated.push(ObjectAssociated {
            id: member.id.clone(),
            name,
            needs_drop: member.needs_drop,
            witness_path: std::iter::once(bound_member(index))
                .chain(member.witness_path.iter().cloned())
                .collect(),
            bound,
        });
    }
}

/// What a supertrait whose object only holds its value names of its associated types: what an
/// operator or an index gives, and what an `IntoIterator` yields and makes.
fn held_members(std_trait: StdTrait) -> &'static [StdMember] {
    const OUTPUT: StdMember = StdMember {
        kind: StdAssociatedType::Output,
        name: "Output",
        prefix: "Held",
        needs_drop: false,
        through: &["Output"],
    };
    const ITERATED: [StdMember; 2] = [
        StdMember {
            kind: StdAssociatedType::Item,
            name: "Item",
            prefix: "IntoIterator",
            needs_drop: false,
            through: &["Item"],
        },
        StdMember {
            kind: StdAssociatedType::IntoIter,
            name: "IntoIter",
            prefix: "IntoIterator",
            needs_drop: false,
            through: &["IntoIter"],
        },
    ];
    match std_trait {
        StdTrait::Binary(_) | StdTrait::Unary(_) | StdTrait::SliceIndex => &[OUTPUT],
        StdTrait::IntoIterator => &ITERATED,
        StdTrait::Fmt(_)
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
        | StdTrait::Termination
        | StdTrait::AtomicPrimitive => &[],
    }
}

/// Adds `formatted` to `formats` once.
fn add_format(formats: &mut Vec<Formatted>, formatted: Formatted) {
    if !formats.contains(&formatted) {
        formats.push(formatted);
    }
}

impl SwiftCodegen<'_> {
    /// What a trait object of `trait_item` holds of its supertraits, the `Item` of an `Iterator`
    /// one added to `associated`.
    pub(super) fn held_supertraits(
        &self,
        trait_item: &Trait,
        associated: &mut Vec<ObjectAssociated>,
    ) -> Result<HeldSupertraits, ShapeRefusal> {
        use ShapeRefusal::{Internal, Unsupported};
        let mut held = HeldSupertraits {
            supertraits: Vec::new(),
            refined: Vec::new(),
            witnessed: Vec::new(),
            callables: Vec::new(),
            formats: Vec::new(),
            errors: false,
        };
        // A function supertrait holds no record, so it is a bound of `Self` the trait declares
        // rather than one of the supertraits whose records an impl's holds.
        for (index, bound) in trait_item.generics.bounds.iter().enumerate() {
            if is_self(&bound.self_ty)
                && let Some(callable) = object_callable(trait_item, bound, bound_member(index))
            {
                held.callables.push(callable);
            }
        }
        for (place, supertrait) in trait_item.supertraits.iter().enumerate() {
            if trait_item
                .generics
                .bounds
                .iter()
                .position(|bound| bound == supertrait)
                .is_some_and(|index| {
                    held.callables
                        .iter()
                        .any(|callable| callable.witness == bound_member(index))
                })
            {
                continue;
            }
            if !self.witnessed(supertrait) {
                continue;
            }
            if let Some(formatted) = Formatted::of(supertrait.trait_id) {
                add_format(&mut held.formats, formatted);
                continue;
            }
            let Some(index) = trait_item
                .generics
                .bounds
                .iter()
                .position(|bound| bound == supertrait)
            else {
                return Err(Internal(
                    "rydshift: a supertrait of a trait object's trait that is not one of its bounds",
                ));
            };
            let inherited = match supertrait.trait_id {
                TraitId::Std(StdTrait::Any) => Inherited::Any,
                // A double-ended or exact-size iterator is an iterator, whose item its impl of
                // `Iterator` names.
                TraitId::Std(
                    iterating @ (StdTrait::Iterator
                    | StdTrait::DoubleEndedIterator
                    | StdTrait::ExactSizeIterator),
                ) => {
                    let through: &[&str] = if iterating == StdTrait::Iterator {
                        &["Item"]
                    } else {
                        &["Bound0", "Item"]
                    };
                    let item = StdMember {
                        kind: StdAssociatedType::Item,
                        name: "Item",
                        prefix: "Iterator",
                        needs_drop: true,
                        through,
                    };
                    let iterator = TraitRef {
                        trait_id: TraitId::Std(StdTrait::Iterator),
                        self_ty: supertrait.self_ty.clone(),
                        arguments: Vec::new(),
                    };
                    item.add(associated, trait_item, &iterator, index);
                    Inherited::Iterator
                }
                // An error is written both ways, which the object holds as its own formatting.
                TraitId::Std(StdTrait::Error) => {
                    add_format(&mut held.formats, Formatted::Display);
                    add_format(&mut held.formats, Formatted::Debug);
                    held.errors = true;
                    Inherited::Error
                }
                TraitId::User(inherited) => {
                    let inherited_shape = self.object_shape(inherited)?;
                    // The witness of a supertrait whose associated types are bound is generic at
                    // their witnesses, which only an object of its own trait is handed.
                    if inherited_shape.complete
                        && self
                            .object_associated_bounds(&inherited_shape)
                            .is_some_and(|bounds| bounds.is_empty())
                    {
                        held.witnessed.push(supertrait.clone());
                    }
                    let Some(inherited_trait) = self.context.index.trait_item(inherited) else {
                        return Err(Internal(
                            "rydshift: a supertrait of a trait object's trait the crate does not have",
                        ));
                    };
                    add_inherited(
                        associated,
                        trait_item,
                        supertrait,
                        (inherited_trait, &inherited_shape.associated),
                        index,
                    );
                    let reached: Vec<TraitRef> = std::iter::once(supertrait.clone())
                        .chain(
                            inherited_shape
                                .refined
                                .iter()
                                .map(|refined| at_supertrait(refined, inherited_trait, supertrait)),
                        )
                        .collect();
                    let conflicts = reached.iter().any(|candidate| {
                        held.refined
                            .iter()
                            .any(|other| other.trait_id == candidate.trait_id && other != candidate)
                    });
                    if conflicts {
                        Inherited::Viewed(inherited)
                    } else {
                        for candidate in reached {
                            if !held.refined.contains(&candidate) {
                                held.refined.push(candidate);
                            }
                        }
                        for formatted in inherited_shape.formats.iter().copied() {
                            add_format(&mut held.formats, formatted);
                        }
                        held.errors |= inherited_shape.errors;
                        Inherited::User(inherited)
                    }
                }
                // A supertrait whose methods take the value by value is held, and the types it
                // leaves open are the object's: those the trait binds are named where they are
                // bound, as another such supertrait may name its own alike.
                TraitId::Std(std_trait)
                    if std_trait.object_only_holds() && !std_trait.is_marker() =>
                {
                    for member in held_members(std_trait) {
                        if member.bound(trait_item, supertrait).is_none() {
                            member.add(associated, trait_item, supertrait, index);
                        }
                    }
                    Inherited::Held
                }
                TraitId::Std(std_trait) => {
                    let Some(standard) =
                        Standard::of(std_trait).filter(|standard| standard.viewed())
                    else {
                        return Err(Unsupported(
                            "a trait object of a trait with a supertrait of the standard library's",
                        ));
                    };
                    // A dereference's object names what it dereferences to.
                    if let Standard::Deref | Standard::DerefMut = standard {
                        // A mutable dereference names it through its `Deref`, its witness's
                        // first bound.
                        let through: &[&str] = if standard == Standard::DerefMut {
                            &["Bound0", "Target"]
                        } else {
                            &["Target"]
                        };
                        let target = StdMember {
                            kind: StdAssociatedType::Target,
                            name: "Target",
                            prefix: "Deref",
                            needs_drop: false,
                            through,
                        };
                        target.add(associated, trait_item, supertrait, index);
                    }
                    Inherited::Standard(standard)
                }
            };
            let Some(step) = SupertraitStep::to(&trait_item.supertraits, place) else {
                return Err(Internal(
                    "rydshift: a supertrait a trait object does not hold",
                ));
            };
            held.supertraits.push(ObjectSupertrait {
                inherited,
                step,
                witness: bound_member(index),
                trait_ref: supertrait.clone(),
            });
        }
        Ok(held)
    }
}

/// `ty`, of `inherited_trait` at its own parameters, at the arguments `supertrait`, a bound by the
/// trait, gives them.
fn at_arguments(ty: &Type, inherited_trait: &Trait, supertrait: &TraitRef) -> Type {
    let params: Vec<GenericParam> = inherited_trait
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .cloned()
        .collect();
    substituted_arguments(ty, &params, &supertrait.arguments)
}

/// `refined`, a supertrait `inherited_trait` refines at its own parameters, at the arguments
/// `supertrait`, the bound by `inherited_trait` of a trait it is a supertrait of, gives them.
fn at_supertrait(refined: &TraitRef, inherited_trait: &Trait, supertrait: &TraitRef) -> TraitRef {
    let at = |ty: &Type| at_arguments(ty, inherited_trait, supertrait);
    TraitRef {
        trait_id: refined.trait_id,
        self_ty: at(&refined.self_ty),
        arguments: refined
            .arguments
            .iter()
            .map(|argument| argument.map_type(at))
            .collect(),
    }
}
