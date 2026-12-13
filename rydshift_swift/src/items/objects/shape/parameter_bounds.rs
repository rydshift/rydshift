//! The bounds a trait object's trait, and each supertrait of the crate's its namespace declares a
//! witness of, declare of other than `Self`, as `Made: Debug` of `trait Conv<Made: Debug>`. An impl's
//! witness names the impl of each, so the object's witnesses are generic at them, which whoever
//! names a witness gives from the proofs the vtable proof carries of them
//! (`ProofSource::Vtable::reached`).

use std::cell::Cell;

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::bounds::{fixed_at_object, fixed_equality, fixed_trait_ref};
use super::inherited_object;
use super::{Inherited, ObjectMember, ObjectShape, is_self};
use crate::SwiftCodegen;
use crate::generics::callables::{Erased, ErasedOf, erased};
use crate::items::objects::declaration::{owner_member_index, owner_opened};
use crate::items::objects::supertrait_witness_name;
use crate::items::objects::viewed::viewed_requirement;
use crate::swift::Type as SwiftType;

/// A bound of other than `Self` a trait object's witnesses are generic at the impl of.
pub(crate) struct ParameterBound {
    /// The trait that declares it.
    pub(crate) symbol: SymbolId,
    /// Its position among that trait's bounds.
    pub(crate) position: usize,
    /// The object of that trait it is reached at, at the owner's types.
    pub(crate) object: TraitObject,
    /// It at the types of that object.
    pub(crate) bound: TraitRef,
    /// What that trait fixes the associated types of it to, at the same types.
    pub(crate) projections: Vec<ProjectionEquality>,
    /// Those that name a parameter the trait takes as a function, as the trait declares them: the
    /// protocol holds that parameter otherwise than the object does.
    pub(crate) erased: Vec<ProjectionEquality>,
    /// Which of the witnesses' generics its impl is: every trait that declares the same bound of
    /// the same type names one impl.
    pub(crate) generic: usize,
}

/// Whether `ty` names one of `params`.
fn names_any(ty: &Type, params: &[Erased]) -> bool {
    let named = Cell::new(false);
    ty.replaced(&|part| {
        if let Type::Parameter(param) = part
            && params.iter().any(|known| known.param == *param)
        {
            named.set(true);
        }
        None
    });
    named.get()
}

/// A supertrait of the crate's a trait object's namespace declares a witness of: its object at
/// the owner's types, each view of the value the owner's object reaches it through, and the name
/// of its witness.
pub(crate) struct ReachedSupertrait<'ir> {
    pub(crate) shape: ObjectShape<'ir>,
    pub(crate) object: TraitObject,
    /// The requirement of each object on the way that views the value as the next, in order.
    pub(crate) route: Vec<String>,
    pub(crate) name: String,
}

impl<'ir> SwiftCodegen<'ir> {
    /// Each supertrait of the crate's that `owner`'s trait has, directly or through another, once
    /// at each of the objects `object`, the owner's, reaches it at: those the owner's namespace
    /// declares a witness of.
    pub(crate) fn reached_supertrait_objects(
        &self,
        owner: &ObjectShape<'ir>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<ReachedSupertrait<'ir>>> {
        let mut reached: Vec<ReachedSupertrait<'ir>> = Vec::new();
        let mut pending = Vec::new();
        self.reached_supertraits(owner, object, &[], &mut pending, place)?;
        while let Some((shape, inherited, route)) = pending.pop() {
            if reached
                .iter()
                .any(|seen| seen.shape.symbol == shape.symbol && seen.object == inherited)
            {
                continue;
            }
            self.reached_supertraits(&shape, &inherited, &route, &mut pending, place)?;
            let Some(path) = self.context.index.path(self.context.krate, shape.symbol) else {
                self.error(
                    place,
                    "rydshift: a supertrait the Swift back end cannot name",
                );
                return None;
            };
            // The same trait at other arguments is a witness of its own.
            let before = reached
                .iter()
                .filter(|seen| seen.shape.symbol == shape.symbol)
                .count();
            let name = match before {
                0 => supertrait_witness_name(&path),
                _ => format!("{}_{before}", supertrait_witness_name(&path)),
            };
            reached.push(ReachedSupertrait {
                shape,
                object: inherited,
                route,
                name,
            });
        }
        Some(reached)
    }

    /// Each supertrait of the crate's of `shape`'s trait, at the types `object`, its trait's
    /// object reached through `route`, fixes.
    fn reached_supertraits(
        &self,
        shape: &ObjectShape<'ir>,
        object: &TraitObject,
        route: &[String],
        pending: &mut Vec<(ObjectShape<'ir>, TraitObject, Vec<String>)>,
        place: SpanId,
    ) -> Option<()> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let trait_name = self.object_trait_name(shape.symbol)?;
        for supertrait in &shape.supertraits {
            let (symbol, viewed) = match supertrait.inherited {
                Inherited::User(symbol) => (symbol, None),
                Inherited::Viewed(symbol) => (
                    symbol,
                    Some(viewed_requirement(&trait_name, &supertrait.witness)),
                ),
                // The standard library's are the object's own, as its formatting is.
                Inherited::Any
                | Inherited::Iterator
                | Inherited::Error
                | Inherited::Standard(_)
                | Inherited::Held => continue,
            };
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
            let mut stepped = route.to_vec();
            stepped.extend(viewed);
            pending.push((inherited_shape, inherited, stepped));
        }
        Some(())
    }

    /// The bounds of other than `Self` that `owner`'s trait and each supertrait its namespace
    /// declares a witness of declare, each at the generics of the owner's witnesses.
    pub(crate) fn parameter_bounds(
        &self,
        owner: &ObjectShape<'ir>,
        place: SpanId,
    ) -> Option<Vec<ParameterBound>> {
        let opened = owner_opened(owner);
        let mut bounds = Vec::new();
        self.declared_parameter_bounds(owner, &opened, &mut bounds)?;
        for reached in self.reached_supertrait_objects(owner, &opened, place)? {
            self.declared_parameter_bounds(&reached.shape, &reached.object, &mut bounds)?;
        }
        Some(bounds)
    }

    /// The bounds whose impls `owner`'s witnesses are generic at beside those of associated types,
    /// in the order of those generics, each at the types `object`, the owner's, gives it. Two
    /// generics stay two where the object gives their bounds the same type.
    pub(crate) fn parameter_bounds_at(
        &self,
        owner: &ObjectShape<'ir>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Vec<TraitRef>> {
        let opened = owner_opened(owner);
        let given = |ty: &Type| {
            ty.replaced(&|part| {
                if matches!(part, Type::TraitObject(named) if **named == opened) {
                    return Some(Type::TraitObject(Box::new(object.clone())));
                }
                owner_member_index(owner, part)
                    .and_then(|index| owner.associated.get(index))
                    .and_then(|member| member.fixed(object))
            })
        };
        let mut distinct = 0usize;
        Some(
            self.parameter_bounds(owner, place)?
                .iter()
                .filter(|reached| {
                    let first = reached.generic == distinct;
                    if first {
                        distinct = distinct.saturating_add(1);
                    }
                    first
                })
                .map(|reached| reached.bound.map_types(given))
                .collect(),
        )
    }

    fn declared_parameter_bounds(
        &self,
        shape: &ObjectShape<'ir>,
        object: &TraitObject,
        bounds: &mut Vec<ParameterBound>,
    ) -> Option<()> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let functions = erased(&trait_item.generics, ErasedOf::Parent);
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if !is_self(&bound.self_ty) && self.witnessed(bound) {
                let (erased, fixed): (Vec<_>, Vec<_>) = trait_item
                    .generics
                    .projections
                    .iter()
                    .filter(|equality| {
                        matches!(
                            &equality.projection,
                            Type::Projection { trait_ref, .. } if **trait_ref == *bound
                        )
                    })
                    .partition(|equality| names_any(&equality.value, &functions));
                let bound = fixed_trait_ref(shape, object, bound);
                let generic = bounds
                    .iter()
                    .find(|declared| declared.bound == bound)
                    .map(|declared| declared.generic)
                    .or_else(|| {
                        bounds
                            .iter()
                            .map(|declared| declared.generic.saturating_add(1))
                            .max()
                    })
                    .unwrap_or(0);
                bounds.push(ParameterBound {
                    symbol: shape.symbol,
                    object: object.clone(),
                    position,
                    bound,
                    projections: fixed
                        .into_iter()
                        .map(|equality| fixed_equality(shape, object, equality))
                        .collect(),
                    erased: erased.into_iter().cloned().collect(),
                    generic,
                });
            }
        }
        Some(())
    }

    /// What the protocol of the trait that declares `reached` writes `ty`, one of that trait's
    /// types, as, each parameter it does not erase at the types of the object.
    pub(crate) fn written_by_protocol(
        &self,
        reached: &ParameterBound,
        ty: &Type,
        place: SpanId,
    ) -> Option<SwiftType> {
        let shape = self.object_shape_at(reached.symbol, Some(place))?;
        let functions = self.erased_trait_parameters(&shape);
        let mut members = Vec::new();
        for associated in &shape.associated {
            if let ObjectMember::Parameter(_, parameter) = &associated.id
                && !functions.contains(parameter)
            {
                let fixed =
                    fixed_at_object(&shape, &reached.object, &Type::Parameter(parameter.clone()));
                members.push((
                    associated.name.clone(),
                    self.swift_type(&fixed, Some(place))?,
                ));
            }
        }
        let written = self.in_trait_scope(&shape, || self.swift_type(ty, Some(place)))?;
        Some(written.substituted(&members))
    }

    /// The proof `proof`, the vtable proof of an impl for a trait object, carries of `bound`, a
    /// bound of other than `Self` at the object's types.
    pub(crate) fn reached_proof<'proof>(
        &self,
        proof: &'proof Proof,
        bound: &TraitRef,
        span: SpanId,
    ) -> Option<&'proof Proof> {
        let ProofSource::Vtable { reached, .. } = proof.source else {
            self.error(
                span,
                "rydshift: the proofs of a trait object's parameters' bounds of other than a vtable proof",
            );
            return None;
        };
        let found = proof
            .nested
            .get(reached..)
            .and_then(|proofs| proofs.iter().find(|proved| proved.trait_ref == *bound));
        if found.is_none() {
            self.error(
                span,
                "rydshift: a trait object's vtable proof without the impl of a bound its trait declares of other than `Self`",
            );
        }
        found
    }
}
