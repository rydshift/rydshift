//! Associated projections appearing in function signatures.

use std::collections::{HashMap, HashSet};

use rydshift_ir::adt::Adt;
use rydshift_ir::call::{ConstArgument, TraitId};
use rydshift_ir::generics::{GenericArgument, Generics, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::place_projection;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::super::calls::records::members::runtime_bound;
use super::super::names::Positional;
use super::super::types::held_as_runtime_hasher;
use super::super::types::known::Computed;
use super::substitutions::{substitute_trait_ref, substitute_trait_type};

/// How far a dictionary's type is followed through the bounds a trait declares on its
/// associated types. A trait whose associated type is bound by the trait itself never ends.
const NESTED_BOUNDS: usize = 4;

pub(crate) fn collect_projections(ty: &Type, output: &mut Vec<Type>) {
    match ty {
        Type::Projection { trait_ref, .. } => {
            output.push(ty.clone());
            collect_projections(&trait_ref.self_ty, output);
            for argument in trait_ref.types() {
                collect_projections(argument, output);
            }
        }
        Type::Reference { pointee, .. } | Type::Slice(pointee) => {
            collect_projections(pointee, output);
        }
        Type::Tuple(fields) | Type::Adt(_, fields, _) | Type::Std(_, fields) => {
            for field in fields {
                collect_projections(field, output);
            }
        }
        Type::Array { element, .. } => collect_projections(element, output),
        Type::Function {
            params,
            output: result,
            ..
        } => {
            for param in params {
                collect_projections(param, output);
            }
            collect_projections(result, output);
        }
        Type::Host(host) => {
            for argument in host.arguments() {
                collect_projections(argument, output);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::TraitObject(_)
        | Type::Parameter(_) => {}
    }
}

/// What is bound of the associated types where a member of an impl's record is written: the
/// equalities around it, and the type parameters named for the rest.
pub(super) struct BoundProjections {
    values: HashMap<Type, Type>,
    names: HashMap<Type, String>,
    bound_names: HashSet<Type>,
}

impl TsCodegen<'_, '_> {
    /// Binds the associated types the signature of a method with generics of its own mentions,
    /// for its member of an impl's record: each equality it declares, and a type parameter for
    /// each other projection of its own type parameters, named after those already bound. Gives
    /// what was bound before, and the names the member declares as its own.
    pub(super) fn bind_own_projections<'t>(
        &self,
        own: &Generics,
        signature: impl IntoIterator<Item = &'t Type>,
    ) -> (BoundProjections, Vec<String>) {
        let before = BoundProjections {
            values: self.projections.snapshot(),
            names: self.projection_names.borrow().clone(),
            bound_names: self.bound_names.borrow().clone(),
        };
        self.projections.extend(
            own.projections
                .iter()
                .map(|equality| (equality.projection.clone(), equality.value.clone())),
        );
        let mut unresolved = Vec::new();
        for ty in signature {
            collect_projections(ty, &mut unresolved);
        }
        unresolved.extend(self.bound_projections(None, own));
        // What the traits of the method's own bounds bring, as `IntoIterator` its item: not the
        // projections a bound is on, as `Self::Item: Ord`'s, which are the trait's own.
        let introduced: Vec<Type> = own
            .bounds
            .iter()
            .filter(|bound| runtime_bound(bound.trait_id))
            .flat_map(|bound| self.dictionary_projections(bound))
            .map(|projection| self.projection_key(&projection))
            .collect();
        // A projection of the method's own type parameters is its own, whatever is bound around
        // it, and so is one a bound of the method's own introduces, which nothing around names.
        // One a bound of the method's own introduces is fixed only by an equality of the method's,
        // as every record of the trait writes it, whatever the scope knows of the type.
        let own_fixed: Vec<&Type> = own
            .projections
            .iter()
            .map(|equality| &equality.projection)
            .collect();
        unresolved.retain(|projection| {
            // What TypeScript tells the projection apart by, which a type generic over types of
            // its own is not of the arguments it gives them.
            let key = self.projection_key(projection);
            let mut mentioned = Vec::new();
            key.collect_parameters(&mut mentioned);
            let fixed = if introduced.contains(&key) {
                own_fixed.contains(&projection)
            } else {
                self.projections.contains(projection)
            };
            !fixed
                && !held_as_runtime_hasher(projection)
                && (mentioned
                    .iter()
                    .any(|parameter| own.params.iter().any(|param| param.id == *parameter))
                    || !self
                        .projection_names
                        .borrow()
                        .contains_key(&self.projection_key(projection)))
        });
        let mut unresolved: Vec<Type> = unresolved
            .iter()
            .map(|projection| self.projection_key(projection))
            .collect();
        unresolved.sort_by_key(|projection| format!("{projection:?}"));
        unresolved.dedup();
        // The first names no projection bound around the method has, which an entry the scope
        // bound again under another name may leave out of order.
        let taken: HashSet<String> = self.projection_names.borrow().values().cloned().collect();
        let names: Vec<String> = (0..)
            .map(|index| Positional::Associated.name(index))
            .filter(|name| !taken.contains(name))
            .take(unresolved.len())
            .collect();
        self.bound_names.borrow_mut().extend(
            unresolved
                .iter()
                .filter(|key| introduced.contains(key))
                .cloned(),
        );
        self.projection_names
            .borrow_mut()
            .extend(unresolved.into_iter().zip(names.iter().cloned()));
        (before, names)
    }

    /// What the record factory of `implementation` declares a type parameter for of the
    /// associated types the type it is for names, as that type is at `selected`: each its
    /// argument there, in the order the factory declares them (`bind_own_projections`).
    pub(crate) fn factory_projections(&self, implementation: &Impl, selected: &Type) -> Vec<Type> {
        let (Type::Adt(host, declared, _), Type::Adt(_, given, _)) =
            (&implementation.self_ty, selected)
        else {
            return Vec::new();
        };
        let count = self
            .index
            .adt(*host)
            .map_or(declared.len(), Adt::type_argument_count);
        let own = &implementation.generics;
        let mut projected: Vec<(&Type, &Type)> = declared
            .iter()
            .zip(given)
            .skip(count)
            .filter(|(projection, _)| {
                let mut mentioned = Vec::new();
                projection.collect_parameters(&mut mentioned);
                matches!(projection, Type::Projection { .. })
                    && !own
                        .projections
                        .iter()
                        .any(|equality| equality.projection == **projection)
                    && mentioned
                        .iter()
                        .any(|parameter| own.params.iter().any(|param| param.id == *parameter))
            })
            .collect();
        projected.sort_by_key(|(projection, _)| format!("{projection:?}"));
        projected.dedup_by(|later, earlier| later.0 == earlier.0);
        projected
            .into_iter()
            .map(|(_, value)| value.clone())
            .collect()
    }

    /// What the bounds of a crate's traits among `bounds` fix their associated types' own
    /// associated types as, of the types the bounds name: `Item = u8` of `type Bytes: Iterator<Item =
    /// u8>` makes `<<S as Source>::Bytes as Iterator>::Item` a `u8` wherever `S: Source`.
    pub(crate) fn fixed_by_traits<'t>(
        &self,
        bounds: impl IntoIterator<Item = &'t TraitRef>,
    ) -> Vec<(Type, Type)> {
        let mut fixed = Vec::new();
        // Each bound, and each supertrait of the crate's of one, once: what a trait's own
        // equalities fix of its supertraits is fixed of the bound's type too.
        let mut pending: Vec<TraitRef> = bounds.into_iter().cloned().collect();
        let mut seen: Vec<TraitRef> = Vec::new();
        while let Some(bound) = pending.pop() {
            if seen.contains(&bound) {
                continue;
            }
            let Some(declaration) = self.index.user_trait(bound.trait_id) else {
                seen.push(bound);
                continue;
            };
            let equalities = declaration
                .associated_types
                .iter()
                .flat_map(|associated| &associated.projections)
                .chain(&declaration.generics.projections);
            for equality in equalities {
                fixed.push((
                    substitute_trait_type(&equality.projection, declaration, &bound),
                    substitute_trait_type(&equality.value, declaration, &bound),
                ));
            }
            pending.extend(
                declaration
                    .supertraits
                    .iter()
                    .filter(|supertrait| matches!(supertrait.trait_id, TraitId::User(_)))
                    .map(|supertrait| substitute_trait_ref(supertrait, declaration, &bound)),
            );
            seen.push(bound);
        }
        fixed
    }

    /// `ty` with each projection in it as TypeScript tells projections apart: of its trait's own
    /// arguments, and of no constant that is a parameter. No TypeScript type depends on the value
    /// a constant parameter takes, and a type generic over types of its own is a `TypeLambda` of
    /// its arguments (`families.rs`), so every value of one is the one type it is named by.
    pub(crate) fn projection_key(&self, ty: &Type) -> Type {
        if let Some(key) = self.projections.computed(Computed::Key, ty) {
            return key;
        }
        let key = self.unkept_projection_key(ty);
        self.projections.remember(Computed::Key, ty, &key);
        key
    }

    fn unkept_projection_key(&self, ty: &Type) -> Type {
        ty.replaced(&|part| {
            let Type::Projection {
                trait_ref,
                associated,
            } = part
            else {
                return None;
            };
            let trait_arguments = self.index.user_trait(trait_ref.trait_id).map(|trait_item| {
                trait_item
                    .generics
                    .params
                    .iter()
                    .filter(|param| !param.id.is_self)
                    .count()
            });
            Some(Type::Projection {
                trait_ref: Box::new(TraitRef {
                    trait_id: trait_ref.trait_id,
                    // A type the scope knows, projected or an argument of the trait, is that
                    // type, as an impl's record of `Self::Output: Mode` is of what the impl fixes
                    // `Output` at, and `G: Parser<Self::Output>` of it too.
                    self_ty: self.projection_key(&self.known_projections(&trait_ref.self_ty)),
                    arguments: trait_ref
                        .arguments
                        .iter()
                        .enumerate()
                        .filter(|(position, _)| {
                            trait_arguments.is_none_or(|count| *position < count)
                        })
                        .filter_map(|(_, argument)| match argument {
                            GenericArgument::Type(ty) => Some(GenericArgument::Type(
                                self.projection_key(&self.known_projections(ty)),
                            )),
                            // A constant's value tells two projections apart; a parameter, a
                            // value no TypeScript type knows, does not.
                            GenericArgument::Const(ConstArgument::Parameter(_)) => None,
                            GenericArgument::Const(constant) => {
                                Some(GenericArgument::Const(constant.clone()))
                            }
                        })
                        .collect(),
                }),
                associated: associated.clone(),
            })
        })
    }

    /// The associated types a function's signature names that no equality of its generics or
    /// of those around it binds, in the order the function declares a type parameter for each.
    pub(crate) fn unresolved_projections<'t>(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
        signature: impl IntoIterator<Item = &'t Type>,
    ) -> Vec<Type> {
        let fixed = self.fixed_by_traits(
            parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&own.bounds),
        );
        let bound: Vec<&Type> = parent
            .into_iter()
            .flat_map(|generics| &generics.projections)
            .chain(&own.projections)
            .map(|equality| &equality.projection)
            .chain(fixed.iter().map(|(projection, _)| projection))
            .collect();
        let mut unresolved = Vec::new();
        for ty in signature {
            collect_projections(ty, &mut unresolved);
        }
        unresolved.extend(self.bound_projections(parent, own));
        unresolved.retain(|projection| {
            !bound.contains(&projection)
                && !held_as_runtime_hasher(projection)
                && self.declared_projection(projection).is_none()
        });
        let mut unresolved: Vec<Type> = unresolved
            .iter()
            .map(|projection| self.projection_key(projection))
            .collect();
        unresolved.sort_by_key(|projection| format!("{projection:?}"));
        unresolved.dedup();
        unresolved
    }

    /// Restores what was bound before `bind_own_projections`.
    pub(super) fn restore_projections(&self, before: BoundProjections) {
        self.projections.replace(before.values);
        *self.projection_names.borrow_mut() = before.names;
        *self.bound_names.borrow_mut() = before.bound_names;
    }

    /// The associated types the dictionary of `bound` is written with: every one of a trait
    /// of this crate, and the one a standard trait's methods return.
    pub(crate) fn dictionary_projections(&self, bound: &TraitRef) -> Vec<Type> {
        let returned = |associated: StdAssociatedType| vec![AssociatedTypeId::Std(associated)];
        let associated: Vec<AssociatedTypeId> = if let TraitId::User(_) = bound.trait_id {
            self.index
                .user_trait(bound.trait_id)
                .map(|declaration| {
                    declaration
                        .associated_types
                        .iter()
                        .map(|associated| associated.id.clone())
                        .collect()
                })
                .unwrap_or_default()
        } else if matches!(
            bound.trait_id,
            TraitId::Std(
                StdTrait::Binary(_)
                    | StdTrait::Unary(_)
                    | StdTrait::Index
                    | StdTrait::SliceIndex
                    | StdTrait::Future
            )
        ) {
            returned(StdAssociatedType::Output)
        } else if bound.trait_id == TraitId::Std(StdTrait::Iterator) {
            returned(StdAssociatedType::Item)
        } else if bound.trait_id == TraitId::Std(StdTrait::IntoIterator) {
            vec![
                AssociatedTypeId::Std(StdAssociatedType::Item),
                AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            ]
        } else if bound.trait_id == TraitId::Std(StdTrait::FromStr) {
            returned(StdAssociatedType::Err)
        } else if bound.trait_id == TraitId::Std(StdTrait::ToOwned) {
            returned(StdAssociatedType::Owned)
        } else if bound.trait_id == TraitId::Std(StdTrait::BuildHasher) {
            returned(StdAssociatedType::Hasher)
        } else if matches!(
            bound.trait_id,
            TraitId::Std(StdTrait::TryFrom | StdTrait::TryInto)
        ) {
            returned(StdAssociatedType::Error)
        } else if bound.trait_id == TraitId::Std(StdTrait::Try) {
            vec![
                AssociatedTypeId::Std(StdAssociatedType::Output),
                AssociatedTypeId::Std(StdAssociatedType::Residual),
            ]
        } else if bound.trait_id == TraitId::Std(StdTrait::Residual) {
            returned(StdAssociatedType::TryType)
        } else if let Some(borrowed) = place_projection(bound) {
            // What the method borrows is named by the supertrait that declares it.
            return vec![borrowed];
        } else {
            Vec::new()
        };
        associated
            .into_iter()
            .map(|associated| Type::Projection {
                trait_ref: Box::new(bound.clone()),
                associated,
            })
            .collect()
    }

    /// The associated types the signature of a function with these bounds mentions through
    /// its dictionaries, beside the ones its own types name.
    pub(crate) fn bound_projections(&self, parent: Option<&Generics>, own: &Generics) -> Vec<Type> {
        let mut found = Vec::new();
        for bound in parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&own.bounds)
            .filter(|bound| runtime_bound(bound.trait_id))
        {
            self.collect_dictionary_projections(bound, &mut found, NESTED_BOUNDS);
        }
        found
    }

    /// The associated types a record of `bound` is written with, as far as `NESTED_BOUNDS`
    /// follows its trait's supertraits and the bounds it declares on its associated types.
    pub(super) fn record_projections(&self, bound: &TraitRef) -> Vec<Type> {
        let mut found = Vec::new();
        self.collect_dictionary_projections(bound, &mut found, NESTED_BOUNDS);
        found
    }

    /// The associated types the dictionary of `bound` is written with, and those of the
    /// records it keeps for its trait's supertraits and for the bounds its trait declares on its
    /// associated types.
    fn collect_dictionary_projections(
        &self,
        bound: &TraitRef,
        found: &mut Vec<Type>,
        depth: usize,
    ) {
        collect_projections(&bound.self_ty, found);
        for argument in bound.types() {
            collect_projections(argument, found);
        }
        found.extend(self.dictionary_projections(bound));
        let (Some(declaration), Some(deeper)) =
            (self.index.user_trait(bound.trait_id), depth.checked_sub(1))
        else {
            return;
        };
        for supertrait in &declaration.supertraits {
            if runtime_bound(supertrait.trait_id) {
                let selected = substitute_trait_ref(supertrait, declaration, bound);
                self.collect_dictionary_projections(&selected, found, deeper);
            }
        }
        for associated in &declaration.associated_types {
            for associated_bound in &associated.bounds {
                if runtime_bound(associated_bound.trait_id) {
                    let selected = substitute_trait_ref(associated_bound, declaration, bound);
                    self.collect_dictionary_projections(&selected, found, deeper);
                }
            }
        }
    }
}
