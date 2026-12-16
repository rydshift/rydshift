//! What a function's generics bind: the bounds, projections and callable parameters its code
//! is written within, and the parameters its callers hand for its generics.

use rydshift_ir::generics::{GenericParamKind, Generics, TraitRef};
use rydshift_ir::item::Function;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::{Param as JsParam, TypeParam};
use super::super::names::Positional;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// Binds the generics of `function`, within those of `parent`, for code written in their
    /// scope, whose signature is of the types `signature` gives: the projections it leaves
    /// unresolved, each a type parameter of its own.
    pub(crate) fn enter_generics<'t>(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        signature: impl IntoIterator<Item = &'t Type>,
    ) -> Vec<Type> {
        *self.bounds.borrow_mut() = parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&function.generics.bounds)
            .cloned()
            .collect();
        self.projections.clear();
        self.projections.extend(
            parent
                .into_iter()
                .flat_map(|generics| &generics.projections)
                .chain(&function.generics.projections)
                .map(|equality| (equality.projection.clone(), equality.value.clone())),
        );
        let fixed = self.fixed_by_traits(
            parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&function.generics.bounds),
        );
        self.projections.extend(fixed);
        self.projection_names.borrow_mut().clear();
        let unresolved = self.unresolved_projections(parent, &function.generics, signature);
        self.projection_names.borrow_mut().extend(
            unresolved.iter().enumerate().map(|(index, projection)| {
                (projection.clone(), Positional::Associated.name(index))
            }),
        );
        self.types.scope.borrow_mut().clear();
        let bounds = self.bounds.borrow().clone();
        let nested = self.bind_bound_types(&bounds, 0);
        *self.types.nested.borrow_mut() = nested;
        self.callable_parameters.borrow_mut().clear();
        for param in parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&function.generics.params)
        {
            if let GenericParamKind::Type = param.kind
                && let Some(callable) = self.callable_parameter_type(
                    &Type::Parameter(param.id.clone()),
                    parent,
                    &function.generics,
                )
            {
                self.callable_parameters
                    .borrow_mut()
                    .insert(param.id.clone(), callable);
            }
        }
        unresolved
    }

    /// Adds to `params` what callers of `function` hand after its values for its generics: its
    /// const arguments, the record of each bound, layouts, its caller's location where it tracks
    /// it, codecs and the glue of its type arguments.
    pub(crate) fn generic_params(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        params: &mut Vec<JsParam<'a>>,
    ) {
        self.generic_params_bounded(function, parent, &function.generics.bounds, params);
    }

    /// `generic_params`, with `bounds` in place of `function`'s own.
    pub(crate) fn generic_params_bounded(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        bounds: &[TraitRef],
        params: &mut Vec<JsParam<'a>>,
    ) {
        params.extend(
            parent
                .into_iter()
                .flat_map(|generics| &generics.params)
                .chain(&function.generics.params)
                .filter_map(|param| {
                    let GenericParamKind::Const(ty) = &param.kind else {
                        return None;
                    };
                    Some(JsParam {
                        name: self.const_parameter(&param.id),
                        ty: Some(self.compile_type(ty)),
                        optional: false,
                    })
                }),
        );
        self.append_bound_parameters(
            parent
                .into_iter()
                .flat_map(|generics| generics.bounds.iter())
                .chain(bounds.iter()),
            params,
        );
        params.extend(self.bind_layouts(function.symbol));
        // A `#[track_caller]` function is handed its caller's location, before the glue a caller
        // may leave out.
        if function.caller.tracks() {
            params.push(self.caller_param());
        }
        params.extend(self.bind_codecs(function.symbol));
        params.extend(self.bind_parameter_glue(parent, &function.generics));
    }

    /// The type parameters of `function` within `parent`, one for each of the `unresolved`
    /// projections its signature leaves, and one for the nested types of each bound that has some.
    pub(crate) fn generic_type_params(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        unresolved: usize,
    ) -> Vec<TypeParam<'a>> {
        parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&function.generics.params)
            .filter_map(|param| match param.kind {
                // A parameter that stands for a callable is one of its signature.
                GenericParamKind::Type => Some(TypeParam {
                    default: None,
                    name: self.generic_parameter(&param.id),
                    constraint: self
                        .callable_parameters
                        .borrow()
                        .get(&param.id)
                        .map(|callable| self.compile_type(callable)),
                }),
                GenericParamKind::Const(_) => None,
            })
            .chain((0..unresolved).map(|index| {
                let name = Positional::Associated.name(index);
                // One that stands for a callable, by a function-trait bound, is of its signature.
                let callable = self
                    .projection_names
                    .borrow()
                    .iter()
                    .find(|(_, named)| **named == name)
                    .and_then(|(projection, _)| {
                        self.callable_bound_type(projection, parent, &function.generics)
                    });
                match callable {
                    Some(callable) => TypeParam {
                        name,
                        constraint: Some(self.compile_type(&callable)),
                        default: Some(self.compile_type(&callable)),
                    },
                    None => self.associated_type_param(&name),
                }
            }))
            .chain(self.nested_type_params(&self.types.nested.borrow()))
            .collect()
    }
}
