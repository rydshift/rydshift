//! The impl a bound at types that name no parameter selects, as a record written out at a type
//! names the types of its bounds.

use rustc_hash::FxHashMap;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::calls::instantiate::instantiate_type;
use super::resolve::NESTING;

impl<'ir> TsCodegen<'ir, '_> {
    /// The impl `bound`, at types that name no parameter, selects, with the types it is selected
    /// at in the order of its type parameters: the one impl whose trait reference it fits, or of
    /// several, the one whose bounds of the crate's traits hold there. None where no impl does,
    /// or more than one.
    pub(super) fn selected_impl(&self, bound: &TraitRef) -> Option<(&'ir Impl, Vec<Type>)> {
        if names_parameters(&bound.self_ty) || bound.types().any(names_parameters) {
            return None;
        }
        self.selected_within(bound, NESTING)
    }

    /// What the impl the trait reference of `projection`, at types that name no parameter,
    /// selects gives it, as a record written out at a type names the associated types of its
    /// supertraits there.
    pub(crate) fn selected_projection(&self, projection: &Type) -> Option<Type> {
        let selected = self.concrete_projections(projection);
        (selected != *projection).then_some(selected)
    }

    /// `ty` with each projection in it at types that select an impl replaced by what the impl
    /// gives it.
    pub(crate) fn concrete_projections(&self, ty: &Type) -> Type {
        self.selected_projections(ty, NESTING)
    }

    fn selected_within(&self, bound: &TraitRef, depth: usize) -> Option<(&'ir Impl, Vec<Type>)> {
        let deeper = depth.checked_sub(1)?;
        let bound = bound.map_types(|ty| self.selected_projections(ty, deeper));
        let mut fitting: Vec<(&'ir Impl, Vec<Type>)> = self
            .index
            .implementations_of(bound.trait_id)
            .iter()
            .filter_map(|implementation| {
                Some((
                    *implementation,
                    self.fitted(implementation, &bound, deeper)?,
                ))
            })
            .collect();
        if fitting.len() > 1 {
            fitting.retain(|(implementation, arguments)| {
                self.bounds_hold(implementation, arguments, deeper)
            });
        }
        <[_; 1]>::try_from(fitting).ok().map(|[only]| only)
    }

    /// The types `implementation` is at where its trait reference is `bound`, where it fits.
    fn fitted(&self, implementation: &Impl, bound: &TraitRef, depth: usize) -> Option<Vec<Type>> {
        let implemented = implementation.trait_ref.as_ref()?;
        let params: Vec<&GenericParamId> = implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| &param.id)
            .collect();
        let mut fitted = FxHashMap::default();
        fit(&implemented.self_ty, &bound.self_ty, &params, &mut fitted);
        for (pattern, given) in implemented.types().zip(bound.types()) {
            fit(pattern, given, &params, &mut fitted);
        }
        let arguments: Vec<Type> = params
            .iter()
            .map(|param| fitted.get(*param).cloned())
            .collect::<Option<_>>()?;
        let instantiated = implemented.map_types(|ty| {
            self.selected_projections(
                &instantiate_type(ty, &implementation.generics, &arguments),
                depth,
            )
        });
        self.same_trait_ref(&instantiated, bound)
            .then_some(arguments)
    }

    /// Whether each bound of `implementation` of a trait of the crate's holds at `arguments`. A
    /// standard bound is taken to hold, so two impls only it tells apart select neither.
    fn bounds_hold(&self, implementation: &Impl, arguments: &[Type], depth: usize) -> bool {
        implementation.generics.bounds.iter().all(|declared| {
            let bound =
                declared.map_types(|ty| instantiate_type(ty, &implementation.generics, arguments));
            match bound.trait_id {
                TraitId::User(_) => self.selected_within(&bound, depth).is_some(),
                TraitId::Std(_) => true,
            }
        })
    }

    /// `ty` with each projection whose trait reference selects an impl replaced by what the impl
    /// gives it.
    fn selected_projections(&self, ty: &Type, depth: usize) -> Type {
        if !ty.flags().has_projection() {
            return ty.clone();
        }
        ty.replaced(&|part| {
            let Type::Projection {
                trait_ref,
                associated,
            } = part
            else {
                return None;
            };
            if names_parameters(part) || self.is_family(part) {
                return None;
            }
            let deeper = depth.checked_sub(1)?;
            let (implementation, arguments) = self.selected_within(trait_ref, deeper)?;
            let value = implementation
                .associated_types
                .iter()
                .find(|value| value.id == *associated)?;
            Some(self.selected_projections(
                &instantiate_type(&value.ty, &implementation.generics, &arguments),
                deeper,
            ))
        })
    }
}

fn names_parameters(ty: &Type) -> bool {
    ty.mentions_parameters()
}

/// Binds each of `params` `pattern` holds to the type `given` holds in its place.
fn fit(
    pattern: &Type,
    given: &Type,
    params: &[&GenericParamId],
    fitted: &mut FxHashMap<GenericParamId, Type>,
) {
    match (pattern, given) {
        (Type::Parameter(parameter), _) if params.contains(&parameter) => {
            fitted
                .entry(parameter.clone())
                .or_insert_with(|| given.clone());
        }
        (Type::Reference { pointee, .. }, Type::Reference { pointee: held, .. })
        | (Type::Slice(pointee), Type::Slice(held))
        | (
            Type::Array {
                element: pointee, ..
            },
            Type::Array { element: held, .. },
        ) => fit(pointee, held, params, fitted),
        (Type::Tuple(patterns), Type::Tuple(held)) => fit_all(patterns, held, params, fitted),
        (Type::Adt(symbol, patterns, _), Type::Adt(held_symbol, held, _))
            if symbol == held_symbol =>
        {
            fit_all(patterns, held, params, fitted);
        }
        (Type::Std(kind, patterns), Type::Std(held_kind, held)) if kind == held_kind => {
            fit_all(patterns, held, params, fitted);
        }
        (
            Type::Function {
                params: patterns,
                output,
                ..
            },
            Type::Function {
                params: held,
                output: held_output,
                ..
            },
        ) => {
            fit_all(patterns, held, params, fitted);
            fit(output, held_output, params, fitted);
        }
        (
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_),
            _,
        ) => {}
    }
}

fn fit_all(
    patterns: &[Type],
    given: &[Type],
    params: &[&GenericParamId],
    fitted: &mut FxHashMap<GenericParamId, Type>,
) {
    for (pattern, held) in patterns.iter().zip(given) {
        fit(pattern, held, params, fitted);
    }
}
