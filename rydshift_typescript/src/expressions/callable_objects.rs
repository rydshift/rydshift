//! A trait object of a trait with a supertrait of the function traits: the value it was made of is
//! the function it is, which a call of the object calls, an upcast to the function's object is,
//! and generic code taking a function is handed.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericParamKind, Generics, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{
    AssociatedTypeId, CallerTracking, Captures, Cloning, StdAssociatedType, Ty, Type, Tys,
};

use super::super::TsCodegen;
use super::super::items::substitutions::{substitute_trait_ref, substitute_trait_type};
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `ty` is a trait object, behind references and a box, of a trait with a supertrait
    /// of the function traits, directly or through supertraits of the crate's.
    pub(crate) fn callable_object(&self, ty: &Type) -> bool {
        let mut held = ty.peel_references();
        while let Type::Std(StdType::Box, inner) = held
            && let Some(inner) = inner.first()
        {
            held = inner.peel_references();
        }
        let Type::TraitObject(object) = held else {
            return false;
        };
        self.has_callable_supertrait(object.trait_id, &mut Vec::new())
    }

    fn has_callable_supertrait(&self, trait_id: TraitId, seen: &mut Vec<TraitId>) -> bool {
        if seen.contains(&trait_id) {
            return false;
        }
        seen.push(trait_id);
        let Some(declaration) = self.index.user_trait(trait_id) else {
            return false;
        };
        // A function supertrait holds no record, so it is a bound of `Self` the trait declares
        // rather than one of the supertraits whose records an impl's holds.
        let callable = declaration.generics.bounds.iter().any(|bound| {
            matches!(&bound.self_ty, Type::Parameter(param) if param.is_self)
                && matches!(
                    bound.trait_id,
                    TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
                )
        });
        callable
            || declaration
                .supertraits
                .iter()
                .any(|supertrait| self.has_callable_supertrait(supertrait.trait_id, seen))
    }

    /// The function an object of `ty`, behind references and a box, holds, where its trait has a
    /// function supertrait, directly or through supertraits of the crate's: what it takes and
    /// gives, at the types the object fixes.
    pub(crate) fn callable_object_function(&self, ty: &Type) -> Option<Type> {
        let mut held = ty.peel_references();
        while let Type::Std(StdType::Box, inner) = held
            && let Some(inner) = inner.first()
        {
            held = inner.peel_references();
        }
        let Type::TraitObject(object) = held else {
            return None;
        };
        let selected = TraitRef {
            trait_id: object.trait_id,
            self_ty: held.clone(),
            arguments: object.arguments.clone(),
        };
        self.reached_function(&selected, &mut Vec::new())
    }

    fn reached_function(&self, selected: &TraitRef, seen: &mut Vec<TraitId>) -> Option<Type> {
        if seen.contains(&selected.trait_id) {
            return None;
        }
        seen.push(selected.trait_id);
        let declaration = self.index.user_trait(selected.trait_id)?;
        let is_self = |ty: &Type| matches!(ty, Type::Parameter(param) if param.is_self);
        let callable = |trait_id: TraitId| {
            matches!(
                trait_id,
                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
            )
        };
        if let Some(bound) = declaration
            .generics
            .bounds
            .iter()
            .find(|bound| is_self(&bound.self_ty) && callable(bound.trait_id))
        {
            let params = match bound.types().next() {
                Some(Type::Tuple(params)) => params.clone(),
                Some(Type::Unit) | None => Tys::new(Vec::new()),
                Some(other) => Tys::new(vec![other.clone()]),
            };
            let output = declaration
                .generics
                .projections
                .iter()
                .find(|equality| {
                    matches!(&equality.projection, Type::Projection { trait_ref, associated }
                        if *associated == AssociatedTypeId::Std(StdAssociatedType::Output)
                            && is_self(&trait_ref.self_ty)
                            && callable(trait_ref.trait_id))
                })
                .map_or(Type::Unit, |equality| equality.value.clone());
            let function = Type::Function {
                params,
                output: Ty::new(output),
                captures: Captures::Unknown,
                cloning: Cloning::Shares,
                caller: CallerTracking::Own,
            };
            return Some(substitute_trait_type(&function, declaration, selected));
        }
        declaration.supertraits.iter().find_map(|supertrait| {
            let inherited = substitute_trait_ref(supertrait, declaration, selected);
            self.reached_function(&inherited, seen)
        })
    }

    /// `arguments`, the type arguments of a call of a function of `generics`, with each object
    /// of a trait with a function supertrait, where the function takes its parameter as a
    /// function, the function the object holds, which the call hands in its place, and each
    /// function whose results hold a `Cow` one of `proofs` pins as one that gives it kept.
    pub(crate) fn callable_object_arguments(
        &self,
        (arguments, proofs): (&[Type], &[Proof]),
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Vec<Type> {
        let parameters: Vec<_> = parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&own.params)
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .collect();
        arguments
            .iter()
            .enumerate()
            .map(|(position, argument)| {
                let taken = parameters.get(position).and_then(|param| {
                    let param = Type::Parameter(param.id.clone());
                    self.callable_parameter_type(&param, parent, own)
                });
                let Some(taken) = taken else {
                    return argument.clone();
                };
                if let Some(part) = self.kept_function(taken, argument, proofs) {
                    return self.kept_argument(&part, proofs);
                }
                self.callable_object_function(argument)
                    .unwrap_or_else(|| argument.clone())
            })
            .collect()
    }

    /// The function the object `value` holds: the value it was made of.
    pub(crate) fn object_function(&self, value: JsExpression<'a>) -> JsExpression<'a> {
        // An object made of a mutable borrow of a function holds the place it was borrowed from.
        self.js.call(
            self.runtime(RuntimeValue::Deref),
            [self.js.member(value, DynField::Data.as_str())],
        )
    }
}
