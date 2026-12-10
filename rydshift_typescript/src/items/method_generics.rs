//! What a trait method takes for the generics it declares itself, beside its operands. A
//! record's member declares them as its method's function does, so a call through a bound
//! hands them over.

use rydshift_ir::generics::{GenericParamId, GenericParamKind, Generics, TraitRef};
use rydshift_ir::item::{RequirementCaller, Trait, TraitMethod};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::{Js, Param as JsParam};
use super::super::names::Positional;
use super::super::runtime::types::RuntimeType;

/// The parameters a record's member takes for its method's own generics.
pub(super) struct MemberGenerics<'a> {
    /// The method's own type parameters, which the member declares.
    pub type_params: Vec<String>,
    /// Its const parameters, then a dictionary for each of its bounds that has one, then the
    /// layouts each call of the method hands what meets it, then the glue of each type
    /// parameter that may have some. A method's function takes them in that order.
    pub consts: Vec<JsParam<'a>>,
    pub dictionaries: Vec<JsParam<'a>>,
    pub required: Vec<JsParam<'a>>,
    /// The caller's location each call through the trait hands, where it hands one: a call
    /// through a trait object hands none of a method only an impl tracks.
    pub caller: Option<JsParam<'a>>,
    /// The codecs each call of the method hands what meets it (`Layouts::codecs` of the
    /// method), after the caller's location.
    pub codecs: Vec<JsParam<'a>>,
    pub glue: Vec<(GenericParamId, JsParam<'a>)>,
}

impl<'a> MemberGenerics<'a> {
    pub fn const_names(&self) -> Vec<String> {
        self.consts.iter().map(|param| param.name.clone()).collect()
    }

    /// The member as it also takes `codecs`, the codecs each call of the method hands. A
    /// caller's location that may be left out is still a parameter before them, which each call
    /// hands `undefined` where it has none.
    pub fn with_codecs(mut self, codecs: Vec<JsParam<'a>>, js: &Js<'a>) -> Self {
        if !codecs.is_empty()
            && let Some(caller) = self.caller.as_mut()
            && caller.optional
        {
            caller.optional = false;
            caller.ty = caller
                .ty
                .take()
                .map(|ty| js.ty_union(vec![ty, js.ty_undefined()]));
        }
        self.codecs = codecs;
        self
    }

    pub fn codec_names(&self) -> Vec<String> {
        self.codecs.iter().map(|param| param.name.clone()).collect()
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

    /// The generics of an impl record's member, which forwards to its function: a caller's
    /// location it is handed none of, as through a function value, is that function's
    /// definition (`forwarded_caller`), so the location is optional.
    pub fn forwarding(mut self) -> Self {
        if let Some(caller) = self.caller.as_mut() {
            caller.optional = true;
        }
        self
    }

    /// The parameters, in the order a caller passes them after the operands.
    pub fn into_params(self) -> Vec<JsParam<'a>> {
        self.consts
            .into_iter()
            .chain(self.dictionaries)
            .chain(self.required)
            .chain(self.caller)
            .chain(self.codecs)
            .chain(self.glue.into_iter().map(|(_, param)| param))
            .collect()
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The parameters for the own generics `own` of a method. `selected` puts the types of
    /// the impl in a bound that names the trait's parameters. A dictionary is named by the
    /// index of its bound from `first_dictionary` on, and a glue parameter from `first_glue`
    /// on, so that neither takes a name of the item the member is written in. `required` are the
    /// layouts each call of the method hands what meets it, and `caller` whether each hands the
    /// caller's location.
    pub(super) fn member_generics(
        &self,
        own: &Generics,
        selected: &dyn Fn(&TraitRef) -> TraitRef,
        first_dictionary: usize,
        first_glue: usize,
        required: &[bool],
        caller: RequirementCaller,
    ) -> MemberGenerics<'a> {
        let type_parameters = || {
            own.params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
        };
        // The method's own bounds say which of its parameters are sized, whose records are no
        // object's.
        let outer = self.bounds.borrow().clone();
        self.bounds
            .borrow_mut()
            .extend(own.bounds.iter().map(selected));
        let dictionaries = own
            .bounds
            .iter()
            .enumerate()
            // Whether a bound takes a dictionary is the declaration's, the same at every
            // instance, which the dictionary's type is written at.
            .filter(|(_, bound)| bound.mentions_parameters())
            .filter_map(|(index, bound)| {
                self.dictionary_parameter(first_dictionary.saturating_add(index), &selected(bound))
            })
            .collect();
        self.bounds.replace(outer);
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
            dictionaries,
            required: self.bind_required(required),
            codecs: Vec::new(),
            caller: match caller {
                RequirementCaller::Own => None,
                RequirementCaller::Tracked => Some(self.caller_param()),
                RequirementCaller::ImplTracked => Some(JsParam {
                    optional: true,
                    ..self.caller_param()
                }),
            },
            glue: type_parameters()
                .filter(|param| param.may_need_drop)
                .enumerate()
                .map(|(index, param)| {
                    let name = Positional::Drop.name(first_glue.saturating_add(index));
                    let ty = Type::Parameter(param.id.clone());
                    (
                        param.id.clone(),
                        if self.hasher_parameter(&ty, None, own) {
                            self.hasher_glue_parameter(name)
                        } else {
                            self.glue_parameter(name, &ty)
                        },
                    )
                })
                .collect(),
        }
    }

    /// What `method` of `trait_item`, called through a trait object, takes for the generics it
    /// declares itself, in the order a call hands them: the records of its own bounds, its
    /// layouts, its caller's location and its codecs, at the types `written` puts in, which the
    /// object fixes.
    pub(crate) fn object_method_generic_params(
        &self,
        trait_item: &Trait,
        method: &TraitMethod,
        written: &dyn Fn(&Type) -> Type,
    ) -> Vec<JsParam<'a>> {
        self.member_generics(
            &method.generics,
            &|own_bound| own_bound.map_types(written),
            trait_item.generics.bounds.len(),
            Self::glue_parameter_count(&trait_item.generics),
            &self.required_layouts(method.symbol),
            method.caller,
        )
        .with_codecs(self.required_codecs(method.symbol, written), &self.js)
        .into_params()
    }

    /// Each own type parameter of a method that stands for a callable, with its signature. The
    /// type of a trait's record writes such a parameter as its signature: TypeScript relates no
    /// two generic signatures one of whose constraints names another of their type parameters,
    /// and a member generic at the parameter meets the signature. One a record of another bound
    /// names stays a parameter.
    pub(super) fn own_callables(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Vec<(GenericParamId, Type)> {
        own.params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .filter_map(|param| {
                let parameter = Type::Parameter(param.id.clone());
                let recorded = own
                    .bounds
                    .iter()
                    .any(|bound| bound.self_ty == parameter && Self::has_bound_dictionary(bound));
                if recorded {
                    return None;
                }
                let callable = self.callable_parameter_type(&parameter, parent, own)?;
                Some((param.id.clone(), callable))
            })
            .collect()
    }

    /// `own` with each of `callables` written as its signature: no type parameter of it, and its
    /// glue the runtime's `Glue` of the signature, which takes the glue of any callable of it, as
    /// generic code that is itself handed one hands it on.
    pub(super) fn inline_callables(
        &self,
        own: &mut MemberGenerics<'a>,
        callables: &[(GenericParamId, Type)],
    ) {
        let names: Vec<String> = callables
            .iter()
            .map(|(parameter, _)| self.generic_parameter(parameter))
            .collect();
        own.type_params.retain(|name| !names.contains(name));
        for (parameter, param) in &mut own.glue {
            if let Some((_, callable)) = callables.iter().find(|(id, _)| id == parameter) {
                param.ty = Some(self.runtime_type_with_arguments(
                    RuntimeType::Glue,
                    vec![self.compile_type(callable)],
                ));
            }
        }
    }
}
