//! The supertraits a trait object holds: its formatting, the objects of its supertraits of the
//! crate's, `Any`, `Iterator` and `Error` of the standard library's, and the runtime's object of
//! each other supertrait of the standard library's it views the value as (`viewed.rs`).

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::callables::{ObjectCallable, object_callable};
use super::super::standard_kinds::Standard;
use super::{Formatted, Inherited, ObjectAssociated, ObjectMember, ObjectSupertrait, ShapeRefusal};
use crate::SwiftCodegen;
use crate::witnesses::associated::bound_member;

/// What a trait object holds of its trait's supertraits.
pub(super) struct HeldSupertraits {
    pub(super) supertraits: Vec<ObjectSupertrait>,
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
        let projection = Type::Projection {
            trait_ref: Box::new(supertrait.clone()),
            associated: id.clone(),
        };
        let bound = trait_item
            .generics
            .projections
            .iter()
            .find(|equality| equality.projection == projection)
            .map(|equality| equality.value.clone());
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
            witnessed: Vec::new(),
            callables: Vec::new(),
            formats: Vec::new(),
            errors: false,
        };
        for supertrait in &trait_item.supertraits {
            if let Some(index) = trait_item
                .generics
                .bounds
                .iter()
                .position(|bound| bound == supertrait)
                && let Some(callable) = object_callable(trait_item, supertrait, bound_member(index))
            {
                held.callables.push(callable);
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
                    for formatted in inherited_shape.formats.iter().copied() {
                        add_format(&mut held.formats, formatted);
                    }
                    held.errors |= inherited_shape.errors;
                    // The witness of a supertrait whose associated types are bound is generic at
                    // their witnesses, which only an object of its own trait is handed.
                    if inherited_shape.complete
                        && self
                            .object_associated_bounds(&inherited_shape)
                            .is_some_and(|bounds| bounds.is_empty())
                    {
                        held.witnessed.push(supertrait.clone());
                    }
                    Inherited::User(inherited)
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
                        let target = StdMember {
                            kind: StdAssociatedType::Target,
                            name: "Target",
                            prefix: "Deref",
                            needs_drop: false,
                            through: &["Target"],
                        };
                        target.add(associated, trait_item, supertrait, index);
                    }
                    Inherited::Standard(standard)
                }
            };
            held.supertraits.push(ObjectSupertrait {
                inherited,
                witness: bound_member(index),
                trait_ref: supertrait.clone(),
            });
        }
        Ok(held)
    }
}
