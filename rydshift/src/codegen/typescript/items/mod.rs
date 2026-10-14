//! Items.

mod adts;
mod bound_parameters;
mod clone_call;
mod clones;
mod copies;
mod defaults;
mod dictionaries;
mod impl_records;
mod method_generics;
mod projections;
pub(super) mod substitutions;

use std::collections::HashMap;

use oxc_ast::ast::{BinaryOperator, Expression, Statement};

use super::TsCodegen;
use super::body::Dest;
use super::js::{Function as JsFunction, Param as JsParam, TypeParam, Visibility};
use super::names::{Positional, value_case};
use super::runtime::javascript::ReferenceField;
use super::runtime::{RuntimeType, RuntimeValue, ScalarMethod};
use crate::codegen::traits::Codegen;
use crate::ir::call::TraitId;
use crate::ir::generics::GenericParamKind;
use crate::ir::generics::Generics;
use crate::ir::item::{Code, Constant, ConstantKind, ConstantRead, Function, TypeAlias};
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::StdType;
use crate::ir::types::{AssociatedTypeId, Captures, StdAssociatedType, Type};
use projections::collect_projections;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    pub fn type_alias_declaration(&self, alias: &TypeAlias) -> Option<Statement<'a>> {
        let name = self.naming.symbols.get(&alias.symbol)?;
        let type_params: Vec<_> = alias
            .generics
            .params
            .iter()
            .filter_map(|param| match param.kind {
                GenericParamKind::Type => Some(self.generic_parameter(&param.id)),
                GenericParamKind::Const(_) => None,
            })
            .collect();
        Some(self.js.type_alias(
            &name.binding,
            self.naming.exports.contains(&alias.symbol),
            &type_params,
            self.compile_type(&alias.ty),
        ))
    }

    /// A constant or a static as the function that gives its value. A function declaration is
    /// there before any code of its module runs, so a module that reaches it during a cycle of
    /// imports finds it whole: Rust has no order of loading. A constant that is a new value at
    /// each use is computed by each call; any other, and a static, is computed once and kept in
    /// a cell that likewise exists before anything runs.
    pub fn constant_declaration(&self, constant: &Constant) -> Vec<Statement<'a>> {
        let Some(name) = self.naming.symbols.get(&constant.symbol) else {
            return Vec::new();
        };
        let js = &self.js;
        let exported = self.naming.exports.contains(&constant.symbol);
        let mut value = None;
        let computed = self.collect(|| value = Some(self.expression(&constant.value)));
        let value = match value {
            Some(value) => value,
            None => self.rejected(constant.value.span, "rydshift: constant value is missing"),
        };
        let visibility = if exported {
            Visibility::Exported
        } else {
            Visibility::Local
        };
        let mut statements = Vec::new();
        let body = if constant.kind == ConstantKind::Const(ConstantRead::Fresh) {
            let mut body = computed;
            body.push(js.ret(Some(value)));
            body
        } else {
            let cell = self
                .names
                .borrow_mut()
                .fresh(&format!("{}Cell", name.binding));
            let held = ReferenceField::Value.as_str();
            let cell_type = js.ty_object(vec![(
                held.to_owned(),
                self.compile_type(&constant.ty),
                false,
            )]);
            statements.push(js.var_decl(&cell, js.ty_union(vec![cell_type, js.ty_undefined()])));
            let mut fill = computed;
            fill.push(js.expr_stmt(js.assign(
                js.target_ident(&cell),
                js.object([(held.to_owned(), value)]),
            )));
            vec![
                js.if_stmt(
                    js.binary(
                        js.ident(&cell),
                        BinaryOperator::StrictEquality,
                        js.undefined(),
                    ),
                    fill,
                    None,
                ),
                js.ret(Some(js.member(js.ident(&cell), held))),
            ]
        };
        statements.push(js.function_decl(
            &name.binding,
            visibility,
            JsFunction {
                type_params: Vec::new(),
                params: Vec::new(),
                return_type: self.compile_type(&constant.ty),
                body,
            },
        ));
        statements
    }

    pub(in crate::codegen::typescript) fn boundary_namespace(ty: &Type) -> Option<RuntimeValue> {
        match ty {
            Type::Reference {
                mutable: false,
                pointee,
            } => Self::boundary_namespace(pointee),
            Type::Bool => Some(RuntimeValue::Bool),
            Type::Char => Some(RuntimeValue::Char),
            Type::Str | Type::Std(StdType::String, _) => Some(RuntimeValue::Str),
            Type::Int(int) => Some(RuntimeValue::of_int(*int)),
            Type::Float(float) => Some(RuntimeValue::of_float(*float)),
            Type::Unit
            | Type::Never
            | Type::Reference { mutable: true, .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => None,
        }
    }

    fn callable_parameter_type(
        &self,
        ty: &Type,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Option<Type> {
        let Type::Parameter(parameter) = ty else {
            return None;
        };
        let bound = parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&own.bounds)
            .find(|bound| {
                bound.self_ty == *ty
                    && matches!(
                        bound.trait_id,
                        TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
                    )
            })?;
        let params = match bound.arguments.first() {
            // A callable that takes nothing has the empty tuple for its arguments.
            Some(Type::Unit) => &[],
            Some(Type::Tuple(params)) => params.as_slice(),
            Some(param) => std::slice::from_ref(param),
            None => &[],
        };
        let output = parent
            .into_iter()
            .flat_map(|generics| &generics.projections)
            .chain(&own.projections)
            .find_map(|equality| match &equality.projection {
                Type::Projection {
                    trait_ref,
                    associated: AssociatedTypeId::Std(StdAssociatedType::Output),
                } if trait_ref.self_ty == Type::Parameter(parameter.clone()) => {
                    Some(&equality.value)
                }
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(_, _)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            })?;
        Some(Type::Function {
            params: params.to_vec(),
            output: Box::new(output.clone()),
            captures: Captures::None,
        })
    }

    pub(in crate::codegen::typescript) fn hasher_parameter(
        &self,
        ty: &Type,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> bool {
        let parameter = match ty {
            Type::Parameter(parameter) => parameter,
            Type::Reference { pointee, .. } => {
                let Type::Parameter(parameter) = pointee.as_ref() else {
                    return false;
                };
                parameter
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Std(_, _)
            | Type::Projection { .. } => return false,
        };
        parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&own.bounds)
            .any(|bound| {
                bound.self_ty == Type::Parameter(parameter.clone())
                    && bound.trait_id == TraitId::Std(StdTrait::Hasher)
            })
    }

    /// Starts a function's names from the module's, with no locals bound.
    fn start_function_names(&self) {
        *self.names.borrow_mut() = self
            .naming
            .scopes
            .get(&self.module.id)
            .cloned()
            .unwrap_or_default();
        // What the module imports is bound for the whole module from the first function that
        // names it, so no later function may bind its name to something else.
        for local in self
            .imports
            .borrow()
            .values()
            .chain(self.type_imports.borrow().values())
            .chain(self.island_local.borrow().as_ref())
        {
            self.names.borrow_mut().reserve(local);
        }
    }

    fn function(&self, function: &'ir Function, parent: Option<&Generics>) -> JsFunction<'a> {
        self.start_function_names();
        let (parameters, function_body) = match &function.code {
            Code::Body { params, body } => (params, body),
            Code::Island(island) => return self.island_binding(function, island),
        };
        // A const parameter is bound under its own name, which no temporary may take.
        for param in parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&function.generics.params)
        {
            if matches!(param.kind, GenericParamKind::Const(_)) {
                self.names
                    .borrow_mut()
                    .reserve(&self.const_parameter(&param.id));
            }
        }
        *self.locals.borrow_mut() = HashMap::new();
        self.drop_flags.borrow_mut().clear();
        self.part_flags.borrow_mut().clear();
        self.proof_dictionaries.borrow_mut().clear();
        *self.bounds.borrow_mut() = parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&function.generics.bounds)
            .cloned()
            .collect();
        self.projections.borrow_mut().clear();
        self.projections.borrow_mut().extend(
            parent
                .into_iter()
                .flat_map(|generics| &generics.projections)
                .chain(&function.generics.projections)
                .map(|equality| (equality.projection.clone(), equality.value.clone())),
        );
        self.projection_names.borrow_mut().clear();
        let mut unresolved = Vec::new();
        for ty in parameters
            .iter()
            .map(|param| &param.ty)
            .chain(std::iter::once(&function.output))
        {
            collect_projections(ty, &mut unresolved);
        }
        unresolved.extend(self.bound_projections(parent, &function.generics));
        unresolved.retain(|projection| !self.projections.borrow().contains_key(projection));
        unresolved.sort_by_key(|projection| format!("{projection:?}"));
        unresolved.dedup();
        self.projection_names.borrow_mut().extend(
            unresolved.iter().enumerate().map(|(index, projection)| {
                (projection.clone(), Positional::Associated.name(index))
            }),
        );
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
        self.body.set(Some(function_body));
        let mut params: Vec<JsParam<'a>> = parameters
            .iter()
            .map(|param| {
                let wanted = function_body
                    .local(param.local)
                    .map_or_else(|| "_".to_string(), |local| value_case(&local.name));
                JsParam {
                    name: self.bind_local(param.local, &wanted),
                    ty: Some(
                        if self.hasher_parameter(&param.ty, parent, &function.generics) {
                            self.runtime_type(RuntimeType::Hasher)
                        } else {
                            self.callable_parameter_type(&param.ty, parent, &function.generics)
                                .map_or_else(
                                    || self.receiver_type(&param.ty, &param.ty),
                                    |ty| self.compile_type(&ty),
                                )
                        },
                    ),
                    optional: false,
                }
            })
            .collect();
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
                .chain(function.generics.bounds.iter()),
            &mut params,
        );
        params.extend(self.bind_parameter_glue(parent, &function.generics));
        let checked = function.reachable
            && parent.is_none_or(|generics| generics.bounds.is_empty())
            && function.generics.bounds.is_empty();
        let flags = self.parameter_flags(parameters);
        let body = self.collect(|| {
            if checked {
                for (declared, emitted) in parameters.iter().zip(&params) {
                    if let Some(namespace) = Self::boundary_namespace(&declared.ty) {
                        let expect = self.runtime_member(namespace, ScalarMethod::Expect.as_str());
                        let call = self.js.call(expect, [self.js.ident(&emitted.name)]);
                        self.push(self.js.expr_stmt(call));
                    }
                }
            }
            for (declared, emitted) in parameters.iter().zip(&params) {
                if let Some(pattern) = &declared.pattern {
                    self.bind_pattern_value(pattern, self.js.ident(&emitted.name));
                }
            }
            self.expression_into(&function_body.value, &Dest::Return);
        });
        let body = self.dropping_parameters(parameters, flags, body);
        JsFunction {
            type_params: parent
                .into_iter()
                .flat_map(|generics| &generics.params)
                .chain(&function.generics.params)
                .filter_map(|param| match param.kind {
                    GenericParamKind::Type => Some(TypeParam {
                        name: self.generic_parameter(&param.id),
                        constraint: None,
                    }),
                    GenericParamKind::Const(_) => None,
                })
                .chain(unresolved.iter().enumerate().map(|(index, _)| TypeParam {
                    name: Positional::Associated.name(index),
                    constraint: None,
                }))
                .collect(),
            params,
            return_type: self.compile_type(&function.output),
            body,
        }
    }

    pub fn generate_function_value(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
    ) -> Option<Expression<'a>> {
        Some(self.js.function_expr(self.function(function, parent)))
    }

    /// A free function declaration. Associated functions are emitted on their host object.
    pub fn function_declaration(&self, function: &'ir Function) -> Option<Statement<'a>> {
        let name = self.naming.symbols.get(&function.symbol)?;
        let visibility = if self.naming.exports.contains(&function.symbol) {
            Visibility::Exported
        } else {
            Visibility::Local
        };
        Some(
            self.js
                .function_decl(&name.binding, visibility, self.function(function, None)),
        )
    }

    pub fn generate_impl_function(
        &self,
        function: &'ir Function,
        generics: &Generics,
    ) -> Option<Statement<'a>> {
        let name = self.naming.symbols.get(&function.symbol)?;
        Some(self.js.function_decl(
            &name.binding,
            if self.naming.exports.contains(&function.symbol) {
                Visibility::Exported
            } else {
                Visibility::Local
            },
            self.function(function, Some(generics)),
        ))
    }
}
