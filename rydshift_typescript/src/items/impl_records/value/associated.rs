//! Helpers for an impl's associated type values: own-bound dictionary parameters, type/codec
//! instantiation, family drop glue makers, and self-argument matching.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{ConstArgument, Proof, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamKind, TraitRef};
use rydshift_ir::item::{AssociatedTypeDeclaration, AssociatedTypeValue, Impl};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use crate::TsCodegen;
use crate::items::substitutions::substitute_trait_type;
use crate::js::Param as JsParam;
use crate::names::Positional;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// The dictionary parameters a record's member of a bound of the associated type `value` of
    /// `trait_ref`'s trait takes of the bounds the type declares of its own parameters, at the
    /// impl, the first `first` past the impl's: none for a standard trait's, which declares no
    /// type generic over parameters of its own.
    pub(super) fn associated_own_parameters(
        &self,
        trait_ref: &TraitRef,
        value: &AssociatedTypeValue,
        first: usize,
        span: SpanId,
    ) -> Option<Vec<(usize, JsParam<'a>)>> {
        if let TraitId::Std(_) = trait_ref.trait_id {
            return Some(Vec::new());
        }
        let Some(trait_item) = self.index.user_trait(trait_ref.trait_id) else {
            self.error(span, "rydshift: an impl of a trait the crate does not have");
            return None;
        };
        let Some(declaration) = trait_item
            .associated_types
            .iter()
            .find(|declared| declared.id == value.id)
        else {
            self.error(
                span,
                "rydshift: an impl's associated type its trait does not declare",
            );
            return None;
        };
        let written = |ty: &Type| self.associated_value_type(trait_ref, value, ty);
        Some(self.associated_own_dictionaries(
            declaration,
            first,
            &|bound| bound.map_types(written),
            &written,
        ))
    }

    /// The declaration of the associated type `id` of `trait_ref`'s trait, where it is a trait of
    /// the crate's.
    pub(super) fn associated_declaration_of(
        &self,
        trait_ref: &TraitRef,
        id: &AssociatedTypeId,
    ) -> Option<&'ir AssociatedTypeDeclaration> {
        self.index
            .user_trait(trait_ref.trait_id)?
            .associated_types
            .iter()
            .find(|declared| declared.id == *id)
    }

    /// `ty`, of the generics of the declaration of `value`'s associated type, as the record of
    /// the impl of `trait_ref` writes it where it gives the type its value: the trait's parameters
    /// as the impl gives them, the type's own as the impl's value names them.
    pub(super) fn associated_value_type(
        &self,
        trait_ref: &TraitRef,
        value: &AssociatedTypeValue,
        ty: &Type,
    ) -> Type {
        let Some(trait_item) = self.index.user_trait(trait_ref.trait_id) else {
            return ty.clone();
        };
        let Some(declaration) = self.associated_declaration_of(trait_ref, &value.id) else {
            return ty.clone();
        };
        let own = ty.with_arguments(&|parameter| {
            let position = declaration
                .own_params
                .iter()
                .position(|declared| declared.id == *parameter)?;
            value.own_params.get(position).map(GenericParam::argument)
        });
        substitute_trait_type(&own, trait_item, trait_ref)
    }

    /// The codec each use of a bound of the associated type `id` hands the record's member of it,
    /// with the type it is of as `written` writes it and the parameter it is handed as.
    pub(super) fn associated_value_codecs(
        &self,
        id: &AssociatedTypeId,
        written: &dyn Fn(&Type) -> Type,
    ) -> Vec<(Type, String)> {
        let AssociatedTypeId::User(symbol) = id else {
            return Vec::new();
        };
        self.krate
            .layouts_of(symbol.krate)
            .map(|layouts| layouts.codecs(*symbol).to_vec())
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(index, ty)| (written(ty), Positional::RequiredCodec.name(index)))
            .collect()
    }

    /// What makes the glue of `associated`, the type an impl gives an associated type generic
    /// over parameters of its own, of the glue of each type it is given: undefined where the type
    /// it is at them needs none.
    pub(super) fn family_glue_maker(&self, associated: &AssociatedTypeValue) -> JsExpression<'a> {
        let own: Vec<&GenericParam> = associated
            .own_params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .collect();
        let names: Vec<String> = own
            .iter()
            .map(|_| self.names.borrow_mut().fresh("drop"))
            .collect();
        let before = self.parameter_glue.borrow().clone();
        self.parameter_glue.borrow_mut().extend(
            own.iter()
                .zip(&names)
                .map(|(param, name)| (Type::Parameter(param.id.clone()), name.clone())),
        );
        let glue = self.drop_function(&associated.ty);
        *self.parameter_glue.borrow_mut() = before;
        let mut params = self.own_constant_parameters(&associated.own_params);
        params.extend(own.iter().zip(names).map(|(param, name)| JsParam {
            name,
            ty: Some(self.value_glue_type(&Type::Parameter(param.id.clone()))),
            optional: true,
        }));
        let type_params: Vec<String> = own
            .iter()
            .map(|param| self.generic_parameter(&param.id))
            .collect();
        let made = self.js.ty_union(vec![
            self.value_glue_type(&associated.ty),
            self.js.ty_undefined(),
        ]);
        self.js.typed_arrow_expr(
            &type_params,
            params,
            Some(made),
            glue.unwrap_or_else(|| self.js.undefined()),
        )
    }
}

/// Whether `proof`, of an impl, is at that impl's own parameters, its types and its constants:
/// the impl itself as rustc selects it at its own generics.
pub(super) fn own_arguments(implementation: &Impl, proof: &Proof) -> bool {
    let params = &implementation.generics.params;
    let types = params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Type));
    let constants = params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Const(_)));
    types.clone().count() == proof.type_arguments.len()
        && constants.clone().count() == proof.const_arguments.len()
        && types.zip(&proof.type_arguments).all(
            |(param, argument)| matches!(argument, Type::Parameter(held) if *held == param.id),
        )
        && constants.zip(&proof.const_arguments).all(|(param, argument)| {
            matches!(argument, ConstArgument::Parameter(held) if *held == param.id)
        })
}
