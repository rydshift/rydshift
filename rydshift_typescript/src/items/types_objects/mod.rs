//! The associated types of a trait's records where they nest. A record of a trait is generic over
//! each projection it is written with (`record_parameters`), and it holds the records of the
//! bounds its trait declares on its associated types, whose projections are those of a projection
//! in turn: ndarray's `Dimension` bounds `Smaller` and `Larger` by itself, so its projections
//! would multiply with every bound followed. Each associated type bounded by a trait with
//! associated types of its own, with that bound, is a nested pair of the trait instead: one type
//! parameter, of the trait's `Nested` interface, holds the `Types` of each pair's bound, its
//! projections and its own nested pairs in turn. TypeScript reads an interface where a member is
//! named, so a projection any number of bounds deep is a path of indexed accesses into that
//! parameter, `Nested0["N1"]["A0"]`, and each impl declares the interface of what it gives.

mod declarations;
mod object;
mod proofs;
mod render;
mod resolve;
mod scope;
mod select;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericArgument, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

pub(crate) use object::{TypeValue, TypesBase, TypesObject};
pub(crate) use scope::TypesEntry;

use super::super::TsCodegen;
use super::super::calls::records::members::runtime_bound;
use super::dictionaries::records::own_bound;
use super::substitutions::{substitute_trait_ref, substitute_trait_type};

/// What the code generator holds of objects of types.
#[derive(Default)]
pub(crate) struct TypesState {
    /// What each trait's records are written with of its associated types.
    pub(crate) traits: RefCell<HashMap<SymbolId, Rc<TraitTypes>>>,
    /// The objects of the types of the bounds the code being written is within.
    pub(crate) scope: RefCell<Vec<TypesEntry>>,
    /// The bounds of the item being written that declare a type parameter of nested types, with
    /// its name.
    pub(crate) nested: RefCell<Vec<(TraitRef, String)>>,
}

/// What a record of a trait is written with of its associated types, at the trait's own
/// parameters: its `Types` interface has a member for each.
pub(crate) struct TraitTypes {
    /// The projections its record types are generic over, the `A` members, in their order.
    pub(crate) projections: Rc<Vec<Type>>,
    /// Its nested pairs, the `N` members, in the order every crate agrees on.
    pub(crate) nested: Vec<NestedPair>,
}

/// An associated type of a trait, or of one of its supertraits, at the trait's `Self`, and one of
/// the bounds it is declared with whose trait has associated types of its own.
#[derive(Clone, Debug)]
pub(crate) struct NestedPair {
    pub(crate) projection: Type,
    pub(crate) bound: TraitRef,
}

/// The member of a `Types` interface that holds its projection at `index`.
pub(crate) fn projection_member(index: usize) -> String {
    format!("A{index}")
}

/// The member of a `Types` interface that holds its `Nested`.
pub(crate) const NESTED: &str = "N";

/// The member of a `Nested` interface that holds the types of its nested pair at `index`.
pub(crate) fn nested_member(index: usize) -> String {
    format!("N{index}")
}

/// Whether `ty` is `Self`, or a projection of `Self` or of one of those in turn: a type whose
/// associated types a record of the trait names by the trait's own.
fn rooted_at_self(ty: &Type) -> bool {
    match ty {
        Type::Parameter(parameter) => parameter.is_self,
        Type::Projection { trait_ref, .. } => rooted_at_self(&trait_ref.self_ty),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Slice(_)
        | Type::Array { .. }
        | Type::Tuple(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Function { .. }
        | Type::Host(_)
        | Type::TraitObject(_) => false,
    }
}

impl TsCodegen<'_, '_> {
    /// What the records of `trait_item` are written with of its associated types.
    pub(crate) fn trait_types(&self, trait_item: &Trait) -> Rc<TraitTypes> {
        if let Some(known) = self.types.traits.borrow().get(&trait_item.symbol) {
            return Rc::clone(known);
        }
        let types = Rc::new(TraitTypes {
            projections: self.record_parameters(trait_item),
            nested: self.nested_pairs(trait_item),
        });
        self.types
            .traits
            .borrow_mut()
            .insert(trait_item.symbol, Rc::clone(&types));
        types
    }

    /// Whether the records of the trait `trait_id`, one of the crate's, are written with any
    /// associated type: one it or a supertrait of the crate's declares, or one a standard
    /// supertrait's record is generic over. Read of the declarations alone, so a trait that
    /// bounds an associated type by itself asks nothing of its own types.
    pub(crate) fn has_types(&self, trait_id: TraitId) -> bool {
        let mut pending: Vec<&Trait> = self.index.user_trait(trait_id).into_iter().collect();
        let mut seen = HashSet::new();
        while let Some(current) = pending.pop() {
            if !seen.insert(current.symbol) {
                continue;
            }
            if current
                .associated_types
                .iter()
                .any(|associated| !associated.has_own_generics)
            {
                return true;
            }
            for supertrait in &current.supertraits {
                match supertrait.trait_id {
                    TraitId::User(_) => {
                        pending.extend(self.index.user_trait(supertrait.trait_id));
                    }
                    TraitId::Std(_) => {
                        if runtime_bound(supertrait.trait_id)
                            && !self.dictionary_projections(supertrait).is_empty()
                        {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    /// Whether `bound` is a runtime bound of a trait of the crate's whose records are written
    /// with associated types, which an object of its types describes.
    pub(crate) fn typed_bound(&self, bound: &TraitRef) -> bool {
        matches!(bound.trait_id, TraitId::User(_))
            && runtime_bound(bound.trait_id)
            && self.has_types(bound.trait_id)
    }

    /// `bound` and each supertrait of the crate's it has, in turn, at its types: the bounds a
    /// record of it holds the records of, with their declarations.
    pub(crate) fn user_closure<'t>(&'t self, bound: &TraitRef) -> Vec<(&'t Trait, TraitRef)> {
        let mut reached: Vec<(&Trait, TraitRef)> = Vec::new();
        let mut pending = vec![bound.clone()];
        while let Some(current) = pending.pop() {
            if reached.iter().any(|(_, known)| *known == current) {
                continue;
            }
            let Some(declaration) = self.index.user_trait(current.trait_id) else {
                continue;
            };
            pending.extend(
                declaration
                    .supertraits
                    .iter()
                    .filter(|supertrait| {
                        matches!(supertrait.trait_id, TraitId::User(_))
                            && runtime_bound(supertrait.trait_id)
                    })
                    .map(|supertrait| substitute_trait_ref(supertrait, declaration, &current)),
            );
            reached.push((declaration, current));
        }
        reached
    }

    /// Whether `bound` is `within` or a supertrait, of the crate's or a standard one, that a
    /// record of `within` holds.
    pub(crate) fn within_closure(&self, within: &TraitRef, bound: &TraitRef) -> bool {
        self.user_closure(within).iter().any(|(declaration, at)| {
            self.same_trait_ref(at, bound)
                || declaration.supertraits.iter().any(|supertrait| {
                    matches!(supertrait.trait_id, TraitId::Std(_))
                        && self.same_trait_ref(
                            &substitute_trait_ref(supertrait, declaration, at),
                            bound,
                        )
                })
        })
    }

    /// Whether two bounds are one as TypeScript tells types apart.
    pub(crate) fn same_trait_ref(&self, left: &TraitRef, right: &TraitRef) -> bool {
        left.trait_id == right.trait_id
            && left.arguments.len() == right.arguments.len()
            && self.projection_key(&left.self_ty) == self.projection_key(&right.self_ty)
            && left
                .arguments
                .iter()
                .zip(&right.arguments)
                .all(|pair| match pair {
                    (GenericArgument::Type(left), GenericArgument::Type(right)) => {
                        self.projection_key(left) == self.projection_key(right)
                    }
                    (left, right) => left == right,
                })
    }

    /// The bound declared of the associated type `bound`'s self type projects, whose record holds
    /// the record of `bound`: where the self type is a projection of an associated type of a trait
    /// of the crate's bounded by a trait with associated types, whose object of types the object
    /// of the type it projects from holds.
    pub(crate) fn declared_nesting(&self, bound: &TraitRef) -> Option<TraitRef> {
        let Type::Projection {
            trait_ref: inner,
            associated,
        } = &bound.self_ty
        else {
            return None;
        };
        let declaration = self.index.user_trait(inner.trait_id)?;
        let declared = declaration
            .associated_types
            .iter()
            .find(|candidate| candidate.id == *associated && candidate.own_params.is_empty())?;
        declared
            .bounds
            .iter()
            .filter(|candidate| self.typed_bound(candidate))
            .map(|candidate| substitute_trait_ref(candidate, declaration, inner))
            .find(|candidate| self.within_closure(candidate, bound))
    }

    /// Whether `projection` is one the object of the types of another holds, rather than one a
    /// parameter of its own stands for (`declared_nesting`).
    pub(crate) fn nested_projection(&self, projection: &Type) -> bool {
        !self.is_family(projection)
            && matches!(projection, Type::Projection { trait_ref, .. }
                if self.declared_nesting(trait_ref).is_some())
    }

    /// The nested pairs of `trait_item`: each associated type of it or of a supertrait of the
    /// crate's, with each bound it is declared with of a trait with associated types, but for one
    /// the trait fixes as `Self` or a projection of it, whose types are those of that type.
    fn nested_pairs(&self, trait_item: &Trait) -> Vec<NestedPair> {
        let Some(own) = own_bound(trait_item) else {
            return Vec::new();
        };
        let fixed: Vec<Type> = self
            .fixed_in_trait(trait_item)
            .into_iter()
            .filter(|(_, value)| rooted_at_self(value))
            .map(|(projection, _)| self.projection_key(&projection))
            .collect();
        let mut pairs: Vec<NestedPair> = Vec::new();
        for (declaration, at) in self.user_closure(&own) {
            for associated in declaration
                .associated_types
                .iter()
                .filter(|associated| associated.own_params.is_empty())
            {
                let projection = Type::Projection {
                    trait_ref: Box::new(at.clone()),
                    associated: associated.id.clone(),
                };
                let key = self.projection_key(&projection);
                if fixed.contains(&key) {
                    continue;
                }
                for bound in associated
                    .bounds
                    .iter()
                    .filter(|bound| self.typed_bound(bound))
                {
                    let bound = substitute_trait_ref(bound, declaration, &at);
                    if !pairs.iter().any(|pair| {
                        self.projection_key(&pair.projection) == key
                            && self.same_trait_ref(&pair.bound, &bound)
                    }) {
                        pairs.push(NestedPair {
                            projection: projection.clone(),
                            bound,
                        });
                    }
                }
            }
        }
        pairs.sort_by_cached_key(|pair| {
            format!("{:?}", (self.projection_key(&pair.projection), &pair.bound))
        });
        pairs
    }

    /// The position among the nested pairs of the trait `at` is a bound of, of the pair of
    /// `projection` and `bound`, both at `at`'s types.
    pub(crate) fn nested_index(
        &self,
        at: &TraitRef,
        projection: &Type,
        bound: &TraitRef,
    ) -> Option<usize> {
        let declaration = self.index.user_trait(at.trait_id)?;
        let key = self.projection_key(projection);
        self.trait_types(declaration)
            .nested
            .iter()
            .position(|pair| {
                self.projection_key(&substitute_trait_type(&pair.projection, declaration, at))
                    == key
                    && self
                        .same_trait_ref(&substitute_trait_ref(&pair.bound, declaration, at), bound)
            })
    }

    /// The position among the projections of the trait `at` is a bound of, of `projection`, at
    /// `at`'s types.
    pub(crate) fn projection_index(&self, at: &TraitRef, projection: &Type) -> Option<usize> {
        let declaration = self.index.user_trait(at.trait_id)?;
        let key = self.projection_key(projection);
        self.trait_types(declaration)
            .projections
            .iter()
            .position(|candidate| {
                self.projection_key(&substitute_trait_type(candidate, declaration, at)) == key
            })
    }

    /// What the trait of `at` fixes `projection` as, at `at`'s types, where it does.
    pub(crate) fn fixed_at(&self, at: &TraitRef, projection: &Type) -> Option<Type> {
        let declaration = self.index.user_trait(at.trait_id)?;
        let key = self.projection_key(projection);
        self.fixed_in_trait(declaration)
            .into_iter()
            .find(|(fixed, _)| {
                self.projection_key(&substitute_trait_type(fixed, declaration, at)) == key
            })
            .map(|(_, value)| substitute_trait_type(&value, declaration, at))
    }
}
