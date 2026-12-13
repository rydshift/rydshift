//! The associated types of the bounds a trait declares on its associated types and its
//! parameters that a method of its vtable names, as `Listed<Self::Bag>` of `struct Listed<C:
//! IntoIterator>` names the item of `Self::Bag: IntoIterator`, and `fn feed(&mut self, items:
//! &mut I) -> Option<I::Item>` that of the trait's `I: Iterator`. A protocol's existential fixes
//! only its primary associated types, so a requirement that names one is callable on the object
//! only where the object fixes it too: each is an associated type of the object's own, which what
//! the object fixes the bounded type at gives.

use std::cell::RefCell;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericParamId, GenericParamKind, ParamOwner, Placeholder, ProjectionEquality, TraitRef,
};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

use super::{Inherited, ObjectAssociated, ObjectMember, ObjectShape, is_self};
use crate::SwiftCodegen;
use crate::items::objects::declaration::witness_generic;
use crate::swift::Type as SwiftType;
use crate::witnesses::associated::{associated_bound_member, bound_member};

/// An associated type of a bound of one of a trait's own types, which an object of it fixes.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct BoundItem {
    /// It as the trait names it.
    projection: Type,
    /// The trait's type parameters, in the order an object of it fixes them.
    parameters: Vec<GenericParamId>,
    pub(crate) named: ItemNamed,
}

/// Where the object's protocol names the bound's witness that gives a `BoundItem`.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum ItemNamed {
    /// Through an associated type of its own, by these names, for the bound of a parameter at
    /// `parameter` among the trait's or one an associated type declares.
    Own {
        path: Vec<String>,
        parameter: Option<usize>,
    },
    /// In the protocol of a supertrait's object, which it refines.
    Supertrait,
}

/// A bound of one of a trait's own types, whose witness its object's protocol names.
struct NamedBound {
    bound: TraitRef,
    /// The protocol's associated type that is its witness.
    member: String,
    /// The member of the impl's witness that is.
    held: Vec<String>,
    parameter: Option<usize>,
}

/// A bound of other than `Self` a trait declares of its parameters, whose witness its object's
/// protocol names as `member`.
pub(crate) struct NamedParameterBound<'ir> {
    pub(crate) position: usize,
    pub(crate) bound: &'ir TraitRef,
    pub(crate) member: String,
    /// What the trait fixes the associated types of it to.
    pub(crate) projections: Vec<&'ir ProjectionEquality>,
}

/// The type parameters of `trait_item`, in the order an object of it fixes them.
fn type_parameters(trait_item: &Trait) -> Vec<GenericParamId> {
    trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        .map(|param| param.id.clone())
        .collect()
}

/// What the projections `ty` is made of begin at: `I` of `<I::Step as Iterator>::Item`, and
/// `Self::Bag` of `<Self::Bag as IntoIterator>::Item`.
fn projected_root(ty: &Type) -> &Type {
    let mut root = ty;
    while let Type::Projection { trait_ref, .. } = root
        && !is_self(&trait_ref.self_ty)
    {
        root = &trait_ref.self_ty;
    }
    root
}

/// The names a type of a witness is reached by, from the first.
fn names_of(ty: &SwiftType) -> Option<Vec<String>> {
    if let SwiftType::Member {
        base,
        name,
        arguments,
    } = ty
        && arguments.is_empty()
    {
        let mut names = names_of(base)?;
        names.push(name.clone());
        return Some(names);
    }
    if let SwiftType::Named { path, arguments } = ty
        && arguments.is_empty()
    {
        return Some(path.clone());
    }
    None
}

impl<'ir> SwiftCodegen<'ir> {
    /// What the object's protocol of `shape` names the witness of its trait's bound of a
    /// parameter at `position`, apart from any a supertrait's names.
    fn parameter_bound_member(&self, shape: &ObjectShape<'_>, position: usize) -> Option<String> {
        Some(format!(
            "{}_{}",
            self.object_trait_name(shape.symbol)?,
            bound_member(position)
        ))
    }

    /// Each bound of `shape`'s trait on its associated types and on its parameters.
    fn named_bounds(&self, shape: &ObjectShape<'ir>) -> Option<Vec<NamedBound>> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let mut named = Vec::new();
        for bound in self.object_associated_bounds(shape)? {
            let member = shape.associated.get(bound.associated)?;
            let mut held = member.witness_path.clone();
            let last = held.pop()?;
            held.push(associated_bound_member(&last, bound.position));
            named.push(NamedBound {
                bound: bound.bound.clone(),
                member: associated_bound_member(&member.name, bound.position),
                held,
                parameter: None,
            });
        }
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if !is_self(&bound.self_ty) && self.witnessed(bound) {
                named.push(NamedBound {
                    bound: bound.clone(),
                    member: self.parameter_bound_member(shape, position)?,
                    held: vec![bound_member(position)],
                    parameter: Some(position),
                });
            }
        }
        Some(named)
    }

    /// Each bound of a parameter of `shape`'s trait that gives an associated type a method of its
    /// vtable names.
    pub(crate) fn named_parameter_bounds(
        &self,
        shape: &ObjectShape<'ir>,
    ) -> Option<Vec<NamedParameterBound<'ir>>> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let mut named = Vec::new();
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            let names = shape.associated.iter().any(|associated| {
                matches!(
                    &associated.id,
                    ObjectMember::BoundItem(BoundItem {
                        named: ItemNamed::Own { parameter: Some(parameter), .. },
                        ..
                    }) if *parameter == position
                )
            });
            if names {
                named.push(NamedParameterBound {
                    position,
                    bound,
                    member: self.parameter_bound_member(shape, position)?,
                    projections: trait_item
                        .generics
                        .projections
                        .iter()
                        .filter(|equality| {
                            matches!(
                                &equality.projection,
                                Type::Projection { trait_ref, .. } if **trait_ref == *bound
                            )
                        })
                        .collect(),
                });
            }
        }
        Some(named)
    }

    /// Each associated type of a bound of `shape`'s trait, on its associated types or its
    /// parameters, that a method of its vtable names, as an associated type of the object, and
    /// each a supertrait's object names that this one refines.
    pub(super) fn bound_items(&self, shape: &ObjectShape<'ir>) -> Option<Vec<ObjectAssociated>> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let parameters = type_parameters(trait_item);
        let mut items = self.supertrait_items(shape, &parameters)?;
        let written = RefCell::new(Vec::new());
        for method in &shape.methods {
            for ty in method
                .method
                .params
                .iter()
                .chain(std::iter::once(&method.method.output))
            {
                ty.replaced(&|part| {
                    if matches!(part, Type::Projection { .. }) {
                        written.borrow_mut().push(part.clone());
                    }
                    None
                });
            }
        }
        let bounds = self.named_bounds(shape)?;
        let witnesses: Vec<(TraitRef, SwiftType)> = bounds
            .iter()
            .map(|named| (named.bound.clone(), SwiftType::named(&named.member, &[])))
            .collect();
        for projection in written.into_inner() {
            let Type::Projection {
                trait_ref,
                associated,
            } = &projection
            else {
                continue;
            };
            // One of `Self` is the trait's own, or a supertrait's.
            if is_self(&trait_ref.self_ty) {
                continue;
            }
            let Some(mut path) = self
                .with_member_witnesses(witnesses.clone(), || {
                    self.bound_projected_witness(trait_ref)
                })
                .as_ref()
                .and_then(names_of)
            else {
                continue;
            };
            let Some(bound) = bounds
                .iter()
                .find(|named| path.first() == Some(&named.member))
            else {
                continue;
            };
            path.push(self.associated_name(associated)?);
            let name = path.concat();
            if items.iter().any(|held| held.name == name) {
                continue;
            }
            items.push(ObjectAssociated {
                name,
                needs_drop: false,
                witness_path: bound
                    .held
                    .iter()
                    .chain(path.iter().skip(1))
                    .cloned()
                    .collect(),
                bound: Some(projection.clone()),
                id: ObjectMember::BoundItem(BoundItem {
                    parameters: parameters.clone(),
                    named: ItemNamed::Own {
                        path,
                        parameter: bound.parameter,
                    },
                    projection,
                }),
            });
        }
        Some(items)
    }

    /// What the objects of the supertraits `shape`'s refines name of their bounds, of what its
    /// trait leaves open: a supertrait at a type the trait names is fixed where it is refined.
    fn supertrait_items(
        &self,
        shape: &ObjectShape<'ir>,
        parameters: &[GenericParamId],
    ) -> Option<Vec<ObjectAssociated>> {
        let mut items: Vec<ObjectAssociated> = Vec::new();
        for supertrait in &shape.supertraits {
            let Inherited::User(symbol) = supertrait.inherited else {
                continue;
            };
            let inherited = self.object_shape(symbol).ok()?;
            for member in &inherited.associated {
                let ObjectMember::BoundItem(item) = &member.id else {
                    continue;
                };
                let projection = item.projection.replaced(&|part| {
                    let Type::Parameter(parameter) = part else {
                        return None;
                    };
                    let position = item
                        .parameters
                        .iter()
                        .position(|declared| declared == parameter)?;
                    supertrait.trait_ref.types().nth(position).cloned()
                });
                let open = match projected_root(&projection) {
                    Type::Parameter(parameter) => parameters.contains(parameter),
                    Type::Projection { associated, .. } => shape.associated.iter().any(
                        |held| matches!(&held.id, ObjectMember::Associated(id) if id == associated),
                    ),
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
                    | Type::Tuple(_)
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Adt(..)
                    | Type::Std(..)
                    | Type::Host(_) => false,
                };
                if !open || items.iter().any(|held| held.name == member.name) {
                    continue;
                }
                items.push(ObjectAssociated {
                    name: member.name.clone(),
                    needs_drop: false,
                    witness_path: std::iter::once(&supertrait.witness)
                        .chain(&member.witness_path)
                        .cloned()
                        .collect(),
                    bound: Some(projection.clone()),
                    id: ObjectMember::BoundItem(BoundItem {
                        projection,
                        parameters: parameters.to_vec(),
                        named: ItemNamed::Supertrait,
                    }),
                });
            }
        }
        Some(items)
    }
}

impl BoundItem {
    /// What it is where `object` fixes the type it is of: what the standard library's
    /// `into_iter` makes of an iterable of its own, or the projection at the fixed type.
    pub(super) fn fixed(&self, name: &str, object: &TraitObject) -> Type {
        let fixed = self.projection.replaced(&|part| {
            if let Type::Parameter(parameter) = part {
                let position = self
                    .parameters
                    .iter()
                    .position(|declared| declared == parameter)?;
                return object.types().nth(position).cloned();
            }
            if let Type::Projection {
                trait_ref,
                associated,
            } = part
                && is_self(&trait_ref.self_ty)
            {
                return object
                    .associated
                    .iter()
                    .find(|(id, _)| id == associated)
                    .map(|(_, ty)| ty.clone());
            }
            None
        });
        // An object a protocol opens at names of its own declares this one by its name beside
        // them, and a witness the one of an associated type. One of a parameter is what the impl
        // the witness is generic at gives.
        if let Type::Parameter(parameter) = projected_root(&fixed)
            && parameter.owner == ParamOwner::Placeholder(Placeholder::ObjectMember)
            && !(self.of_parameter() && witness_generic(parameter))
        {
            return Type::Parameter(GenericParamId {
                index: 0,
                name: name.to_owned(),
                is_self: false,
                owner: ParamOwner::Placeholder(Placeholder::ObjectMember),
            });
        }
        if let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(associated),
        } = &fixed
            && trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
            && let Some((item, iterator)) = trait_ref.self_ty.made_into_iterator()
        {
            match associated {
                StdAssociatedType::Item => return item,
                StdAssociatedType::IntoIter => return iterator,
                StdAssociatedType::Content
                | StdAssociatedType::Target
                | StdAssociatedType::Output
                | StdAssociatedType::Err
                | StdAssociatedType::Error
                | StdAssociatedType::Residual
                | StdAssociatedType::TryType
                | StdAssociatedType::Owned
                | StdAssociatedType::Hasher => {}
            }
        }
        fixed
    }

    /// Whether it is of a bound of one of the trait's parameters.
    pub(crate) fn of_parameter(&self) -> bool {
        matches!(projected_root(&self.projection), Type::Parameter(_))
    }
}
