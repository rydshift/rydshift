//! What a trait method takes for the generics it declares itself, beside its operands. A
//! record's member declares them as its method's function does, so a call through a bound
//! hands them over.

use rydshift_ir::backend::Codegen;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, Generics, TraitRef};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::Positional;

/// The parameters a record's member takes for its method's own generics.
pub(super) struct MemberGenerics<'a> {
    /// The method's own type parameters, which the member declares.
    pub type_params: Vec<String>,
    /// Its const parameters, then a dictionary for each of its bounds that has one, then the
    /// glue of each type parameter that may have some. A method's function takes them in
    /// that order.
    pub consts: Vec<JsParam<'a>>,
    pub dictionaries: Vec<JsParam<'a>>,
    pub glue: Vec<(GenericParamId, JsParam<'a>)>,
}

impl<'a> MemberGenerics<'a> {
    pub fn const_names(&self) -> Vec<String> {
        self.consts.iter().map(|param| param.name.clone()).collect()
    }

    pub fn dictionary_names(&self) -> Vec<String> {
        self.dictionaries
            .iter()
            .map(|param| param.name.clone())
            .collect()
    }

    /// The glue parameter of each own type parameter that has one.
    pub fn glue_names(&self) -> Vec<(GenericParamId, String)> {
        self.glue
            .iter()
            .map(|(parameter, param)| (parameter.clone(), param.name.clone()))
            .collect()
    }

    /// The parameters, in the order a caller passes them after the operands.
    pub fn into_params(self) -> Vec<JsParam<'a>> {
        self.consts
            .into_iter()
            .chain(self.dictionaries)
            .chain(self.glue.into_iter().map(|(_, param)| param))
            .collect()
    }
}

/// What a caller of a method has to pass for its own generics, whatever they are named.
#[derive(PartialEq, Eq)]
pub(super) struct MemberShape {
    consts: usize,
    dictionaries: Vec<TraitId>,
    glue: Vec<bool>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// The parameters for the own generics `own` of a method. `selected` puts the types of
    /// the impl in a bound that names the trait's parameters. A dictionary is named by the
    /// index of its bound from `first_dictionary` on, and a glue parameter from `first_glue`
    /// on, so that neither takes a name of the item the member is written in.
    pub(super) fn member_generics(
        &self,
        own: &Generics,
        selected: &dyn Fn(&TraitRef) -> TraitRef,
        first_dictionary: usize,
        first_glue: usize,
    ) -> MemberGenerics<'a> {
        let type_parameters = || {
            own.params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
        };
        MemberGenerics {
            type_params: type_parameters()
                .map(|param| self.generic_parameter(&param.id))
                .collect(),
            consts: own
                .params
                .iter()
                .filter_map(|param| {
                    let GenericParamKind::Const(ty) = &param.kind else {
                        return None;
                    };
                    Some(JsParam {
                        name: self.const_parameter(&param.id),
                        ty: Some(self.compile_type(ty)),
                        optional: false,
                    })
                })
                .collect(),
            dictionaries: own
                .bounds
                .iter()
                .enumerate()
                .filter_map(|(index, bound)| {
                    self.bound_dictionary(first_dictionary.saturating_add(index), &selected(bound))
                })
                .collect(),
            glue: type_parameters()
                .filter(|param| param.may_need_drop)
                .enumerate()
                .map(|(index, param)| {
                    let name = Positional::Drop.name(first_glue.saturating_add(index));
                    (
                        param.id.clone(),
                        self.glue_parameter(name, &Type::Parameter(param.id.clone())),
                    )
                })
                .collect(),
        }
    }

    pub(super) fn member_shape(&self, own: &Generics) -> MemberShape {
        MemberShape {
            consts: own
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                .count(),
            dictionaries: own
                .bounds
                .iter()
                .filter(|bound| self.bound_dictionary(0, bound).is_some())
                .map(|bound| bound.trait_id)
                .collect(),
            glue: own
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| param.may_need_drop)
                .collect(),
        }
    }
}
