//! Drop glue handed to generic items. A generic item cannot know what dropping a value of one
//! of its type parameters does, so whoever names the type hands it that type's glue.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};

use super::TsCodegen;
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::js::Param as JsParam;
use crate::codegen::typescript::names::Positional;
use crate::codegen::typescript::runtime::records::RecordParameter;
use crate::ir::generics::{GenericParamId, GenericParamKind, Generics};
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

/// The type parameters of an item, its parent's first, and whether each is handed glue: one
/// that may have some is.
fn type_parameters<'g>(
    parent: Option<&'g Generics>,
    own: &'g Generics,
) -> impl Iterator<Item = (&'g GenericParamId, bool)> {
    parent
        .into_iter()
        .flat_map(|generics| &generics.params)
        .chain(&own.params)
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
        .map(|param| (&param.id, param.may_need_drop))
}

/// The type parameters an item is handed glue for.
fn glue_parameters<'g>(
    parent: Option<&'g Generics>,
    own: &'g Generics,
) -> impl Iterator<Item = &'g GenericParamId> {
    type_parameters(parent, own)
        .filter(|(_, handed)| *handed)
        .map(|(parameter, _)| parameter)
}

impl<'a> TsCodegen<'_, 'a> {
    /// The glue parameters of an item, bound for the body that follows. They come last and are
    /// optional, so a caller with no glue to hand over passes nothing.
    pub(in crate::codegen::typescript) fn bind_parameter_glue(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Vec<JsParam<'a>> {
        self.parameter_glue.borrow_mut().clear();
        glue_parameters(parent, own)
            .enumerate()
            .map(|(index, parameter)| {
                let name = Positional::Drop.name(index);
                self.parameter_glue
                    .borrow_mut()
                    .insert(parameter.clone(), name.clone());
                self.glue_parameter(name, &Type::Parameter(parameter.clone()))
            })
            .collect()
    }

    /// A parameter that takes the glue of `ty`.
    pub(in crate::codegen::typescript) fn glue_parameter(
        &self,
        name: String,
        ty: &Type,
    ) -> JsParam<'a> {
        let glue = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            }],
            self.js.ty_void(),
        );
        JsParam {
            name,
            ty: Some(glue),
            optional: true,
        }
    }

    /// What a record's member hands the function of `parent` it forwards to: for each of the
    /// parent's type parameters what `parent_glue` gives, and for each of the function's own
    /// what `own_glue` gives.
    pub(in crate::codegen::typescript) fn forwarded_glue(
        &self,
        parent: &Generics,
        own: &Generics,
        parent_glue: impl Fn(&GenericParamId) -> Option<JsExpression<'a>>,
        own_glue: impl Fn(&GenericParamId) -> Option<JsExpression<'a>>,
    ) -> Vec<JsExpression<'a>> {
        let glue = glue_parameters(Some(parent), own)
            .map(|parameter| {
                if own.params.iter().any(|param| param.id == *parameter) {
                    own_glue(parameter)
                } else {
                    parent_glue(parameter)
                }
            })
            .collect();
        self.trailing_optional(glue)
    }

    /// The number of glue parameters an item with these generics takes.
    pub(in crate::codegen::typescript) fn glue_parameter_count(generics: &Generics) -> usize {
        glue_parameters(None, generics).count()
    }

    /// The glue a method is handed for its own type parameters, where `arguments` are the
    /// type arguments of `parent` and then its own.
    pub(in crate::codegen::typescript) fn own_glue_arguments(
        &self,
        parent: &Generics,
        own: &Generics,
        arguments: &[Type],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let inherited = type_parameters(None, parent).count();
        let glue = type_parameters(None, own)
            .zip(arguments.iter().skip(inherited))
            .filter(|((_, handed), _)| *handed)
            .map(|(_, argument)| self.drop_function(argument, span))
            .collect();
        self.trailing_optional(glue)
    }

    /// The glue an item is handed for `arguments`, its type arguments in the order of its type
    /// parameters. Trailing ones with no glue are left out.
    pub(in crate::codegen::typescript) fn glue_arguments(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
        arguments: &[Type],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let glue = type_parameters(parent, own)
            .zip(arguments)
            .filter(|((_, handed), _)| *handed)
            .map(|(_, argument)| self.drop_function(argument, span))
            .collect();
        self.trailing_optional(glue)
    }

    /// `values` as arguments for optional parameters: the trailing absent ones left out, and
    /// one in between written as `undefined`.
    pub(in crate::codegen::typescript) fn trailing_optional(
        &self,
        mut values: Vec<Option<JsExpression<'a>>>,
    ) -> Vec<JsExpression<'a>> {
        while values.last().is_some_and(Option::is_none) {
            values.pop();
        }
        values
            .into_iter()
            .map(|value| value.unwrap_or_else(|| self.js.undefined()))
            .collect()
    }

    /// Drops `value` through the glue parameter `name`, when the caller handed one.
    pub(in crate::codegen::typescript) fn parameter_drop(
        &self,
        name: &str,
        value: JsExpression<'a>,
    ) -> Statement<'a> {
        let js = &self.js;
        let handed = js.binary(
            js.ident(name),
            BinaryOperator::StrictInequality,
            js.undefined(),
        );
        js.if_stmt(
            handed,
            vec![js.expr_stmt(js.call(js.ident(name), [value]))],
            None,
        )
    }
}
