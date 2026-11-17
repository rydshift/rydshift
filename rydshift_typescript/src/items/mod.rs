//! Items.

mod adts;
mod bound_parameters;
mod clone_call;
mod clones;
mod constants;
mod copies;
mod defaults;
mod dictionaries;
mod impl_records;
mod method_generics;
mod projections;
mod promised;
pub(super) mod substitutions;
mod try_fold;

use std::collections::HashMap;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::body::Body;
use rydshift_ir::call::TraitId;
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::{Code, Function, TypeAlias};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::translation::Bounds;
use rydshift_ir::types::{
    AssociatedTypeId, CallerTracking, Captures, Cloning, StdAssociatedType, Type,
};

use super::TsCodegen;
use super::body::Dest;
use super::js::{Function as JsFunction, Param as JsParam, TypeParam, Visibility};
use super::names::{Positional, value_case};
use super::runtime::RuntimeType;
use super::types::held_as_runtime_hasher;
use crate::decisions::Decided;

/// What a generated function returns: its own body, or an expression written in it.
#[derive(Clone, Copy)]
enum FunctionBody<'e, 'a> {
    Whole,
    Returning(&'e Expression),
    /// What the callback writes, in the function's scope.
    Made(&'e dyn Fn() -> JsExpression<'a>),
}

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

    /// The type parameters `names` a member declares at `own`, each that stands for a callable
    /// constrained by its signature as `selected` gives it where the member is.
    pub(super) fn callable_type_params(
        &self,
        names: &[String],
        parent: Option<&Generics>,
        own: &Generics,
        selected: impl Fn(&Type) -> Type,
    ) -> Vec<TypeParam<'a>> {
        names
            .iter()
            .map(|name| TypeParam {
                name: name.clone(),
                constraint: own
                    .params
                    .iter()
                    .find(|param| self.generic_parameter(&param.id) == *name)
                    .and_then(|param| {
                        self.callable_parameter_type(
                            &Type::Parameter(param.id.clone()),
                            parent,
                            own,
                        )
                    })
                    .map(|callable| self.compile_type(&selected(&callable))),
            })
            .collect()
    }

    pub(super) fn callable_parameter_type(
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
                | Type::Adt(..)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            })?;
        Some(Type::Function {
            params: params.to_vec(),
            output: Box::new(output.clone()),
            captures: Captures::None,
            cloning: Cloning::Shares,
            // Generic code hands the location to whatever callable it is given, which a
            // `#[track_caller]` closure takes.
            caller: CallerTracking::Tracked,
        })
    }

    /// Whether a parameter or result of type `ty`, of an item with these generics, is held as
    /// the runtime's hasher: a type parameter bound by `Hasher`, the hasher a `BuildHasher`
    /// makes where no equality fixes it, or a borrow of either.
    pub(crate) fn hasher_parameter(
        &self,
        ty: &Type,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> bool {
        let peeled = match ty {
            Type::Reference { pointee, .. } => pointee.as_ref(),
            other => other,
        };
        let generics = || parent.into_iter().chain(std::iter::once(own));
        if held_as_runtime_hasher(peeled) {
            return !generics()
                .flat_map(|generics| &generics.projections)
                .any(|equality| equality.projection == *peeled);
        }
        let Type::Parameter(parameter) = peeled else {
            return false;
        };
        generics()
            .flat_map(|generics| &generics.bounds)
            .any(|bound| {
                bound.self_ty == Type::Parameter(parameter.clone())
                    && bound.trait_id == TraitId::Std(StdTrait::Hasher)
            })
    }

    /// Starts the code of `body`, a function's or a constant's: none of the locals, flags and
    /// dictionaries of the last body it compiled.
    pub(crate) fn start_body(&self, body: &'ir Body) {
        *self.locals.borrow_mut() = HashMap::new();
        self.drop_flags.borrow_mut().clear();
        self.part_flags.borrow_mut().clear();
        self.matched_alternatives.borrow_mut().clear();
        self.proof_dictionaries.borrow_mut().clear();
        self.body.set(Some(body));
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

    /// Generates `body` as the code of `item`, whose translation decides what it does.
    pub(crate) fn within_item<T>(&self, item: SymbolId, body: impl FnOnce() -> T) -> T {
        let outer = self.item.replace(Some(item));
        let generated = body();
        self.item.set(outer);
        generated
    }

    /// What the item being generated is translated with.
    pub(crate) fn decided(&self) -> Decided {
        self.decisions.at(self.item.get())
    }

    /// Whether the item being generated indexes and unwraps on its author's word.
    pub(crate) fn unchecked(&self) -> bool {
        self.decided().bounds == Bounds::Unchecked
    }

    fn function(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        located_callables: bool,
    ) -> JsFunction<'a> {
        self.within_item(function.symbol, || {
            self.function_code(function, parent, located_callables, FunctionBody::Whole)
        })
    }

    /// `function` with its parameters bound as its declaration binds them, and `body` in place
    /// of its body: what a closure written in it is generated within, apart from it.
    pub(crate) fn function_returning(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        body: &Expression,
    ) -> JsFunction<'a> {
        self.within_item(function.symbol, || {
            self.function_code(function, parent, true, FunctionBody::Returning(body))
        })
    }

    /// `function`'s parameters and generics bound as its declaration binds them, returning what
    /// `made` writes in that scope.
    pub(crate) fn function_made(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        made: &dyn Fn() -> JsExpression<'a>,
    ) -> JsFunction<'a> {
        self.within_item(function.symbol, || {
            self.function_code(function, parent, true, FunctionBody::Made(made))
        })
    }

    fn function_code(
        &self,
        function: &'ir Function,
        parent: Option<&Generics>,
        located_callables: bool,
        returned: FunctionBody<'_, 'a>,
    ) -> JsFunction<'a> {
        self.start_function_names();
        self.located_callable_parameters.set(located_callables);
        let (parameters, function_body) = match &function.code {
            Code::Body { params, body } => (params, body),
            Code::Island(island) => return self.island_binding(function, island),
        };
        let try_fold = self.try_fold_override(function);
        self.try_fold.replace(try_fold);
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
        self.start_body(function_body);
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
        let fixed = self.fixed_by_traits(
            parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&function.generics.bounds),
        );
        self.projections.borrow_mut().extend(fixed);
        self.projection_names.borrow_mut().clear();
        let unresolved = self.unresolved_projections(
            parent,
            &function.generics,
            parameters
                .iter()
                .map(|param| &param.ty)
                .chain(std::iter::once(&function.output)),
        );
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
                            self.receiver_type(&param.ty, &param.ty)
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
        params.extend(self.bind_layouts(function.symbol));
        // A `#[track_caller]` function is handed its caller's location, before the glue a caller
        // may leave out.
        if function.caller.tracks() {
            params.push(self.caller_param());
        }
        params.extend(self.bind_codecs(function.symbol));
        params.extend(self.bind_parameter_glue(parent, &function.generics));
        // What a callback writes is no value of the function's output.
        let made = matches!(returned, FunctionBody::Made(_));
        let body = self.bind_parameters(parameters, || match returned {
            FunctionBody::Whole => self.expression_into(&function_body.value, &Dest::Return),
            FunctionBody::Returning(value) => self.expression_into(value, &Dest::Return),
            FunctionBody::Made(made) => {
                let value = made();
                self.push(self.js.ret(Some(value)));
            }
        });
        JsFunction {
            type_params: parent
                .into_iter()
                .flat_map(|generics| &generics.params)
                .chain(&function.generics.params)
                .filter_map(|param| match param.kind {
                    // A parameter that stands for a callable is one of its signature.
                    GenericParamKind::Type => Some(TypeParam {
                        name: self.generic_parameter(&param.id),
                        constraint: self
                            .callable_parameters
                            .borrow()
                            .get(&param.id)
                            .map(|callable| self.compile_type(callable)),
                    }),
                    GenericParamKind::Const(_) => None,
                })
                .chain(unresolved.iter().enumerate().map(|(index, _)| TypeParam {
                    name: Positional::Associated.name(index),
                    constraint: None,
                }))
                .collect(),
            params,
            return_type: if made {
                self.js.ty_unknown()
            } else if self.hasher_parameter(&function.output, parent, &function.generics) {
                self.runtime_type(RuntimeType::Hasher)
            } else {
                self.compile_type(&function.output)
            },
            body,
        }
    }

    /// A free function declaration, and for one that gives a future, the function a
    /// JavaScript caller gets a promise from. Associated functions are emitted on their host
    /// object.
    pub fn function_declarations(&self, function: &'ir Function) -> Vec<Statement<'a>> {
        let Some(name) = self.naming.symbols.get(&function.symbol) else {
            return Vec::new();
        };
        let visibility = if self.naming.exports.contains(&function.symbol) {
            Visibility::Exported
        } else {
            Visibility::Local
        };
        let generated = self.function(function, None, true);
        let promised = self
            .naming
            .promised
            .get(&function.symbol)
            .and_then(|public| {
                let wrapper =
                    self.promised_function(function, &generated, self.js.ident(&name.binding))?;
                Some(self.js.function_decl(public, Visibility::Exported, wrapper))
            });
        let mut statements = vec![self.js.function_decl(&name.binding, visibility, generated)];
        statements.extend(promised);
        statements
    }

    pub fn generate_impl_function(
        &self,
        function: &'ir Function,
        generics: &Generics,
        located_callables: bool,
    ) -> Option<Statement<'a>> {
        let name = self.naming.symbols.get(&function.symbol)?;
        Some(self.js.function_decl(
            &name.binding,
            if self.naming.exports.contains(&function.symbol) {
                Visibility::Exported
            } else {
                Visibility::Local
            },
            self.function(function, Some(generics), located_callables),
        ))
    }
}
