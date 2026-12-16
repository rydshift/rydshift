//! The object of the types of a type at a bound, where code is written.

use rydshift_ir::generics::TraitRef;
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Type};

use super::super::super::TsCodegen;
use super::super::substitutions::{substitute_trait_ref, substitute_trait_type};
use super::{TypeValue, TypesBase, TypesObject};

/// How many objects one is read through at most: what a trait fixes a nested pair at is read in
/// turn, and no chain of equalities Rust accepts comes near this.
pub(super) const NESTING: usize = 64;

impl TsCodegen<'_, '_> {
    /// The object of the types of `bound`, of a trait of the crate's, at its self type, as the
    /// scope names it: a parameter's or one the scope's proofs give, one an object of the type a
    /// projection projects from holds, or the interface of the impl of a type that selects one.
    pub(crate) fn types_object(&self, bound: &TraitRef) -> Option<TypesObject> {
        self.types_object_within(bound, NESTING)
    }

    fn types_object_within(&self, bound: &TraitRef, depth: usize) -> Option<TypesObject> {
        let deeper = depth.checked_sub(1)?;
        let resolved = bound.map_types(|ty| self.concrete_projections(&self.known_projections(ty)));
        if let Some(object) = self.types_object_resolved(&resolved, deeper) {
            return Some(object);
        }
        // A projection whose known value expands to a generic type not in scope still names a
        // nested pair of its inner bound before expansion.
        if resolved != *bound
            && let Some(declared) = self.declared_nesting(bound)
            && let Type::Projection {
                trait_ref: inner,
                associated,
            } = &bound.self_ty
        {
            let object = self.pair_object(inner, associated, &declared, deeper)?;
            return self.navigated(&object, &declared, bound, deeper);
        }
        None
    }

    fn types_object_resolved(&self, bound: &TraitRef, deeper: usize) -> Option<TypesObject> {
        let key = self.projection_key(&bound.self_ty);
        let entry = self
            .types
            .scope
            .borrow()
            .iter()
            .rev()
            .find(|entry| {
                self.projection_key(&entry.self_ty) == key
                    && self.within_closure(&entry.bound, bound)
            })
            .cloned();
        if let Some(entry) = entry {
            return self.navigated(&entry.object, &entry.bound, bound, deeper);
        }
        if let Some(declared) = self.declared_nesting(bound)
            && let Type::Projection {
                trait_ref: inner,
                associated,
            } = &bound.self_ty
        {
            let object = self.pair_object(inner, associated, &declared, deeper)?;
            return self.navigated(&object, &declared, bound, deeper);
        }
        self.concrete_types_object(bound)
    }

    /// The object of the types of `declared`, a bound the trait of `inner` declares of its
    /// associated type `associated`, at `<inner.self_ty as inner>::associated`.
    fn pair_object(
        &self,
        inner: &TraitRef,
        associated: &AssociatedTypeId,
        declared: &TraitRef,
        depth: usize,
    ) -> Option<TypesObject> {
        let projection = Type::Projection {
            trait_ref: Box::new(inner.clone()),
            associated: associated.clone(),
        };
        if let Some(index) = self.nested_index(inner, &projection, declared) {
            return self.types_object_within(inner, depth)?.nested(index);
        }
        // A pair the trait fixes is the type it is fixed as.
        let value = self.fixed_at(inner, &projection)?;
        self.types_object_within(
            &TraitRef {
                self_ty: value,
                ..declared.clone()
            },
            depth,
        )
    }

    /// The object of the types of `to`, a supertrait the trait of `from` has or that trait itself,
    /// of `object`, that of `from`. Both are bounds of one type.
    pub(crate) fn navigated(
        &self,
        object: &TypesObject,
        from: &TraitRef,
        to: &TraitRef,
        depth: usize,
    ) -> Option<TypesObject> {
        if self.same_trait_ref(from, to) {
            return Some(object.clone());
        }
        let declaration = self.index.user_trait(to.trait_id)?;
        let types = self.trait_types(declaration);
        let projections = types
            .projections
            .iter()
            .map(|projection| {
                let at = substitute_trait_type(projection, declaration, to);
                match self.projection_index(from, &at) {
                    Some(index) => object.projection(index),
                    None => Some(TypeValue::Type(self.fixed_at(from, &at).unwrap_or(at))),
                }
            })
            .collect::<Option<Vec<_>>>()?;
        let nested = types
            .nested
            .iter()
            .map(|pair| {
                let projection = substitute_trait_type(&pair.projection, declaration, to);
                let bound = substitute_trait_ref(&pair.bound, declaration, to);
                match self.nested_index(from, &projection, &bound) {
                    Some(index) => object.nested(index),
                    None => {
                        let value = self.fixed_at(from, &projection).unwrap_or(projection);
                        self.types_object_within(
                            &TraitRef {
                                self_ty: value,
                                ..bound
                            },
                            depth.checked_sub(1)?,
                        )
                    }
                }
            })
            .collect::<Option<Vec<_>>>()?;
        Some(TypesObject::Fields {
            projections,
            nested,
        })
    }

    /// The object of the types of `bound` at types that select an impl (`selected_impl`), or at
    /// a trait object, which names each associated type it fixes.
    fn concrete_types_object(&self, bound: &TraitRef) -> Option<TypesObject> {
        if let Type::TraitObject(object) = bound.self_ty.peel_references() {
            return self.object_types(object, bound);
        }
        let (implementation, arguments) = self.selected_impl(bound)?;
        self.impl_types_object(implementation, &arguments, &[])
    }

    /// The object of the types of `bound`, the trait of `object` or a supertrait of it, at the
    /// trait object `object` is: each associated type what the object fixes it at.
    fn object_types(&self, object: &TraitObject, bound: &TraitRef) -> Option<TypesObject> {
        let held = object.trait_ref(bound.self_ty.clone());
        let declaration = self.index.user_trait(held.trait_id)?;
        let types = self.trait_types(declaration);
        let fixed = |projection: &Type| {
            let Type::Projection {
                trait_ref,
                associated,
            } = projection
            else {
                return None;
            };
            object
                .associated
                .iter()
                .find(|(named, _)| named == associated)
                .map(|(_, ty)| ty.clone())
        };
        let projections = types
            .projections
            .iter()
            .map(|projection| {
                let at = substitute_trait_type(projection, declaration, &held);
                TypeValue::Type(fixed(&at).unwrap_or(at))
            })
            .collect();
        let nested = types
            .nested
            .iter()
            .map(|pair| {
                let at = substitute_trait_type(&pair.projection, declaration, &held);
                let bound = substitute_trait_ref(&pair.bound, declaration, &held);
                self.types_object(&TraitRef {
                    self_ty: fixed(&at)?,
                    ..bound
                })
            })
            .collect::<Option<Vec<_>>>()?;
        self.navigated(
            &TypesObject::Fields {
                projections,
                nested,
            },
            &held,
            bound,
            NESTING,
        )
    }

    /// The type `projection`, of a type whose associated types an object of types holds, is read
    /// from that object as: a projection nested pairs reach (`nested_projection`), or one of a
    /// type an impl's interface is declared over.
    pub(crate) fn projection_through_types(&self, projection: &Type) -> Option<TypeValue> {
        let Type::Projection { trait_ref, .. } = projection else {
            return None;
        };
        let declared = match self.declared_nesting(trait_ref) {
            Some(declared) => declared,
            None => self.named_entry(trait_ref)?,
        };
        let object = self.types_object(&declared)?;
        let value = match self.projection_index(&declared, projection) {
            Some(index) => object.projection(index),
            None => self.fixed_at(&declared, projection).map(TypeValue::Type),
        }?;
        // An object that holds the projection as the projection itself names it otherwise.
        match &value {
            TypeValue::Type(ty) if self.projection_key(ty) == self.projection_key(projection) => {
                None
            }
            TypeValue::Type(_) | TypeValue::Member(..) => Some(value),
        }
    }

    /// The bound of the scope's whose object of types is a parameter that holds them whole, of
    /// `trait_ref`'s self type, where its record holds that of `trait_ref`.
    fn named_entry(&self, trait_ref: &TraitRef) -> Option<TraitRef> {
        let key = self.projection_key(&trait_ref.self_ty);
        self.types
            .scope
            .borrow()
            .iter()
            .rev()
            .find(|entry| {
                matches!(
                    entry.object,
                    TypesObject::Named {
                        base: TypesBase::Parameter(_),
                        ..
                    }
                ) && self.projection_key(&entry.self_ty) == key
                    && self.within_closure(&entry.bound, trait_ref)
            })
            .map(|entry| entry.bound.clone())
    }
}
