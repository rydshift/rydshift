//! Explicit type arguments of calls to functions of the crate, and the const arguments a call
//! hands.

use std::collections::HashMap;

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Call, ConstArgument};
use rydshift_ir::generics::{GenericParam, GenericParamKind};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// The type arguments a call writes out, of a callee that takes `given` and gives `output`
    /// here: those of its type parameters, then those of the associated types it declares a
    /// type parameter for, each what the call's own types, which rustc normalizes, show it is.
    /// A call that cannot show one leaves them all to inference.
    pub(super) fn explicit_type_arguments<'t>(
        &self,
        call: &Call,
        symbol: SymbolId,
        given: impl IntoIterator<Item = &'t Type>,
        output: &Type,
    ) -> Vec<TSType<'a>> {
        let Some(declaration) = self.index.function(symbol) else {
            return call
                .type_arguments
                .iter()
                .map(|argument| self.generic_argument_type(argument))
                .collect();
        };
        // A value of the program's that implements a function trait is handed as the function
        // made of it, whose type the callee's parameter takes, so the call shows no argument.
        if call.type_arguments.contains(&Type::Never) || Self::converts_program_callables(call) {
            return Vec::new();
        }
        let function = declaration.function;
        let parent = declaration.parent_generics;
        let parameters: Vec<&GenericParam> = parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&function.generics.params)
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .collect();
        let instantiated = |ty: &Type| {
            ty.with_parameters(&|parameter| {
                parameters
                    .iter()
                    .position(|param| param.id == *parameter)
                    .and_then(|position| call.type_arguments.get(position))
                    .cloned()
            })
        };
        let declared = function.parameter_types();
        let mut shown = HashMap::new();
        for (declared, given) in declared.iter().zip(given) {
            bind_projections(&instantiated(declared), given, &mut shown);
        }
        bind_projections(&instantiated(&function.output), output, &mut shown);
        // Each projection as the callee's type parameters name it, apart from constants.
        let shown: HashMap<Type, Type> = shown
            .into_iter()
            .map(|(projection, value)| (self.projection_key(&projection), value))
            .collect();
        let associated: Option<Vec<TSType<'a>>> = self
            .unresolved_projections(
                parent,
                &function.generics,
                declared
                    .iter()
                    .map(AsRef::as_ref)
                    .chain(std::iter::once(&function.output)),
            )
            .iter()
            .map(|projection| {
                shown
                    .get(&self.projection_key(&instantiated(projection)))
                    .map(|value| self.generic_argument_type(value))
            })
            .collect();
        let Some(associated) = associated else {
            return Vec::new();
        };
        // An object with a function supertrait is handed as the function it holds.
        let handed =
            self.callable_object_arguments(&call.type_arguments, parent, &function.generics);
        parameters
            .iter()
            .zip(handed.iter())
            .map(|(param, argument)| {
                let parameter = Type::Parameter(param.id.clone());
                let callable = self
                    .callable_parameter_type(&parameter, parent, &function.generics)
                    .is_some();
                match argument {
                    Type::Reference { pointee, .. } if callable => {
                        self.generic_argument_type(pointee)
                    }
                    _ => self.generic_argument_type(argument),
                }
            })
            .chain(associated)
            .collect()
    }
}

/// Binds each projection `pattern` holds to the type `given` holds in its place. A `!` there
/// binds nothing, as a call handed `!` as a type argument writes none, and nor does a projection
/// of no parameter the caller names, which rustc could not normalize either.
fn bind_projections(pattern: &Type, given: &Type, shown: &mut HashMap<Type, Type>) {
    match (pattern, given) {
        (Type::Projection { .. }, Type::Never) => {}
        (Type::Projection { .. }, Type::Projection { .. }) if !names_parameters(given) => {}
        (Type::Projection { .. }, _) => {
            shown
                .entry(pattern.clone())
                .or_insert_with(|| given.clone());
        }
        (Type::Reference { pointee, .. }, Type::Reference { pointee: held, .. })
        | (Type::Slice(pointee), Type::Slice(held))
        | (
            Type::Array {
                element: pointee, ..
            },
            Type::Array { element: held, .. },
        ) => {
            bind_projections(pointee, held, shown);
        }
        (Type::Tuple(patterns), Type::Tuple(held)) => bind_all(patterns, held, shown),
        (Type::Adt(symbol, patterns, _), Type::Adt(held_symbol, held, _))
            if symbol == held_symbol =>
        {
            bind_all(patterns, held, shown);
        }
        (Type::Std(kind, patterns), Type::Std(held_kind, held)) if kind == held_kind => {
            bind_all(patterns, held, shown);
        }
        (
            Type::Function { params, output, .. },
            Type::Function {
                params: held_params,
                output: held_output,
                ..
            },
        ) => {
            bind_all(params, held_params, shown);
            bind_projections(output, held_output, shown);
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
            | Type::Reference { .. }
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

fn names_parameters(ty: &Type) -> bool {
    let mut found = Vec::new();
    ty.collect_parameters(&mut found);
    !found.is_empty()
}

fn bind_all(patterns: &[Type], given: &[Type], shown: &mut HashMap<Type, Type>) {
    for (pattern, held) in patterns.iter().zip(given) {
        bind_projections(pattern, held, shown);
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn const_argument(
        &self,
        argument: &ConstArgument,
        span: SpanId,
    ) -> JsExpression<'a> {
        match argument {
            ConstArgument::Parameter(parameter) => self.js.ident(&self.const_parameter(parameter)),
            ConstArgument::Value { value, ty } => self.literal(value, ty, span),
            ConstArgument::Built { expression, .. } => self.compile_expr(expression),
        }
    }
}
