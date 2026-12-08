//! What the scope of an item holds of the objects of its bounds' types, and the type parameters
//! and arguments of their nested types.

use oxc_ast::ast::TSType;
use rydshift_ir::call::Proof;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::TypeParam;
use super::super::super::names::Positional;
use super::super::super::naming::records::RecordForm;
use super::super::substitutions::substitute_trait_type;
use super::{TypeValue, TypesBase, TypesObject};

/// The object of the types of a bound the scope holds, of a type it names.
#[derive(Clone, Debug)]
pub(crate) struct TypesEntry {
    pub(crate) self_ty: Type,
    pub(crate) bound: TraitRef,
    pub(crate) object: TypesObject,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether an item with `bound` among its bounds declares a type parameter for the nested
    /// types of it: one of a trait with nested pairs whose object no other object holds.
    pub(crate) fn nested_parameter(&self, bound: &TraitRef) -> bool {
        self.typed_bound(bound)
            && self.declared_nesting(bound).is_none()
            && self
                .index
                .user_trait(bound.trait_id)
                .is_some_and(|declaration| !self.trait_types(declaration).nested.is_empty())
    }

    /// Those of `bounds` an impl's interface declares a type parameter for, which holds the types
    /// of each whole: each of a trait with associated types whose object no other object holds.
    pub(crate) fn interface_bounds<'b>(&self, bounds: &'b [TraitRef]) -> Vec<&'b TraitRef> {
        bounds
            .iter()
            .filter(|bound| self.typed_bound(bound) && self.declared_nesting(bound).is_none())
            .collect()
    }

    /// Holds, for code written within `bounds`, the object of the types of each of them a
    /// parameter's own projections stand for: its projections those parameters, and its nested
    /// types a type parameter of their own, named after the first `first` such ones. Gives each
    /// bound that declares one, with its name.
    pub(crate) fn bind_bound_types(
        &self,
        bounds: &[TraitRef],
        first: usize,
    ) -> Vec<(TraitRef, String)> {
        let mut named = Vec::new();
        for bound in bounds
            .iter()
            .filter(|bound| self.typed_bound(bound) && self.declared_nesting(bound).is_none())
        {
            let Some(declaration) = self.index.user_trait(bound.trait_id) else {
                continue;
            };
            let types = self.trait_types(declaration);
            let projections = types
                .projections
                .iter()
                .map(|projection| {
                    TypeValue::Type(substitute_trait_type(projection, declaration, bound))
                })
                .collect();
            let nested = if types.nested.is_empty() {
                Vec::new()
            } else {
                let name = Positional::Nested.name(first.saturating_add(named.len()));
                named.push((bound.clone(), name.clone()));
                (0..types.nested.len())
                    .map(|index| TypesObject::Named {
                        base: TypesBase::Nested(name.clone(), types.nested.len()),
                        path: vec![index],
                    })
                    .collect()
            };
            self.types.scope.borrow_mut().push(TypesEntry {
                self_ty: bound.self_ty.clone(),
                bound: bound.clone(),
                object: TypesObject::Fields {
                    projections,
                    nested,
                },
            });
        }
        named
    }

    /// Holds `object` as the object of the types of `bound` for code written in the scope.
    pub(crate) fn bind_types(&self, bound: &TraitRef, object: TypesObject) {
        self.types.scope.borrow_mut().push(TypesEntry {
            self_ty: bound.self_ty.clone(),
            bound: bound.clone(),
            object,
        });
    }

    /// The type parameters `named` declares: each `Nested0 extends TraitNested`, which defaults
    /// to its constraint, as it follows parameters of associated types that have defaults.
    pub(crate) fn nested_type_params(&self, named: &[(TraitRef, String)]) -> Vec<TypeParam<'a>> {
        named
            .iter()
            .map(|(bound, name)| TypeParam {
                name: name.clone(),
                constraint: Some(self.trait_interface(bound.trait_id, RecordForm::Nested)),
                default: Some(self.trait_interface(bound.trait_id, RecordForm::Nested)),
            })
            .collect()
    }

    /// What a use of an item with `declared` among its bounds gives each type parameter of
    /// nested types it declares, at the bound `instantiate` makes of each: the nested types the
    /// proof of it among `proofs` gives, or those the scope holds of it. None where neither
    /// shows them.
    pub(crate) fn nested_arguments<'d>(
        &self,
        declared: impl IntoIterator<Item = &'d TraitRef>,
        instantiate: impl Fn(&TraitRef) -> TraitRef,
        proofs: &[Proof],
    ) -> Option<Vec<TSType<'a>>> {
        declared
            .into_iter()
            .filter(|bound| self.nested_parameter(bound))
            .map(|bound| {
                let bound = instantiate(bound);
                let object = proofs
                    .iter()
                    .find(|proof| self.same_trait_ref(&proof.trait_ref, &bound))
                    .and_then(|proof| self.proof_types_object(proof))
                    .or_else(|| self.types_object(&bound))?;
                Some(self.nested_object_type(&object))
            })
            .collect()
    }
}
