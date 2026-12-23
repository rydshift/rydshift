//! Items.

mod adts;
mod body_state;
mod bound_parameters;
mod clone_call;
mod clones;
mod constants;
mod copies;
mod copy_values;
mod defaults;
pub(crate) mod dictionaries;
mod families;
mod generic_scope;
pub(crate) mod impl_records;
mod method_generics;
mod overloads;
mod projected_bounds;
pub(crate) mod projections;
mod promised;
mod proved_families;
pub(super) mod substitutions;
mod try_fold;
pub(crate) mod types_objects;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::call::TraitId;
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::Reached;
use rydshift_ir::item::{Code, Function, TypeAlias};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{
    AssociatedTypeId, CallerTracking, Captures, Cloning, StdAssociatedType, Ty, Type, Tys,
};

use super::TsCodegen;
use super::body::Dest;
use super::body::diverges;
use super::expressions::addressed::signatures::Slot;
use super::js::{Function as JsFunction, Param as JsParam, TypeParam, Visibility};
use super::names::value_case;
use super::runtime::RuntimeValue;
use super::runtime::types::RuntimeType;
use super::types::held_as_runtime_hasher;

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
            TypeParam::unconstrained(&type_params),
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
            .map(|name| {
                let callable = own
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
                    .map(|callable| self.compile_type(&selected(&callable)));
                match callable {
                    Some(callable) => TypeParam {
                        name: name.clone(),
                        constraint: Some(callable),
                        default: None,
                    },
                    // One that stands for an associated type generic over types of its own is a
                    // `TypeLambda`.
                    None => self.associated_type_param(name),
                }
            })
            .collect()
    }

    /// The callable `ty`, a type parameter of an item with these generics, stands for by its
    /// function-trait bound.
    pub(crate) fn callable_parameter_type(
        &self,
        ty: &Type,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Option<Type> {
        let Type::Parameter(_) = ty else {
            return None;
        };
        self.callable_bound_type(ty, parent, own)
    }

    /// The callable `ty`, a type parameter or a projection, stands for by its function-trait bound.
    pub(crate) fn callable_bound_type(
        &self,
        ty: &Type,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Option<Type> {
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
        let params = match bound.types().next() {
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
                } if trait_ref.self_ty == *ty => Some(&equality.value),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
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
            params: Tys::new(params.to_vec()),
            output: Ty::new(output.clone()),
            captures: Captures::None,
            cloning: Cloning::Shares,
            // Generic code hands the location to whatever callable it is given, which a
            // `#[track_caller]` closure takes.
            caller: CallerTracking::Tracked,
        })
    }

    /// Whether a parameter or result of type `ty`, of an item with these generics, is held as
    /// the runtime's hasher: what a `BuildHasher` makes where no equality fixes it, or a borrow
    /// of that.
    pub(crate) fn hasher_parameter(
        &self,
        ty: &Type,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> bool {
        let made = match ty {
            Type::Reference { pointee, .. } => pointee.as_ref(),
            other => other,
        };
        held_as_runtime_hasher(made)
            && !parent
                .into_iter()
                .chain([own])
                .flat_map(|generics| &generics.projections)
                .any(|equality| equality.projection == *made)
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
            Code::Body { body, .. } if let Some(object) = self.holds_object(function) => {
                return self.object_holds_binding(function, object, body);
            }
            Code::Body { params, body } => (params, body),
            Code::Island(island) => {
                // A slice of values the island keeps crosses as where they are, which the
                // binding names; translated code holds a slice of handles.
                let outer = self.island_signature.replace(true);
                let binding = match &island.reached {
                    Reached::Whole(export) => self.island_binding(function, island, export),
                    Reached::Proxies { body, proxied, .. }
                        if self.makes_object_holder(function) =>
                    {
                        self.object_holder_binding(function, parent, island, (body, proxied))
                    }
                    Reached::Proxies {
                        export,
                        body,
                        proxied,
                    } => self.proxied_binding(function, parent, island, (export, body, proxied)),
                    Reached::Instances(instances) => {
                        self.instances_binding(function, parent, island, instances)
                    }
                };
                self.island_signature.set(outer);
                return self.tracked_binding(function, binding);
            }
            Code::Declared { .. } => {
                self.error_unplaced("rydshift: a function of a linked crate declared without its body; this is a bug in rydshift");
                return JsFunction {
                    type_params: Vec::new(),
                    params: Vec::new(),
                    return_type: self.js.ty_never(),
                    body: Vec::new(),
                };
            }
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
        let storage = self.place_storage();
        let unresolved = self.enter_generics(
            function,
            parent,
            parameters
                .iter()
                .map(|param| &param.ty)
                .chain(std::iter::once(&function.output)),
        );
        self.refuse_unkept_receiver(function, parameters.first().map(|param| &param.ty));
        self.refuse_unkept_signature(function, parameters);
        self.enter_function(function, (parameters, function_body));
        let mut params: Vec<JsParam<'a>> = parameters
            .iter()
            .enumerate()
            .map(|(position, param)| {
                let wanted = function_body
                    .local(param.local)
                    .map_or_else(|| "_".to_string(), |local| value_case(&local.name));
                let ty = match &param.ty {
                    Type::Reference { pointee, .. }
                        if self.signature_ref(function, Slot::Parameter(position), &param.ty) =>
                    {
                        self.addressed_type(pointee)
                    }
                    // An addressed reference its callers hand as the value.
                    Type::Reference {
                        mutable: false,
                        pointee,
                    } if self.addressed_pointee(pointee) => {
                        self.value_addressed(param.local);
                        self.compile_type(pointee)
                    }
                    _ if self.hasher_parameter(&param.ty, parent, &function.generics) => {
                        self.runtime_type(RuntimeType::Hasher)
                    }
                    _ => self.receiver_type(&param.ty, &param.ty),
                };
                JsParam {
                    name: self.bind_local(param.local, &wanted),
                    ty: Some(ty),
                    optional: false,
                }
            })
            .collect();
        let returns_addressed = self.signature_ref(function, Slot::Output, &function.output);
        self.returns_addressed.set(returns_addressed);
        self.generic_params(function, parent, &mut params);
        // What a callback writes is no value of the function's output.
        let made = matches!(returned, FunctionBody::Made(_));
        let returned_value = match &returned {
            FunctionBody::Whole => Some(&function_body.value),
            FunctionBody::Returning(value) => Some(*value),
            FunctionBody::Made(_) => None,
        };
        let mut body = match returned {
            FunctionBody::Whole => self.bind_parameters(parameters, || {
                self.expression_into(&function_body.value, &Dest::Return);
            }),
            FunctionBody::Returning(value) => self.bind_parameters(parameters, || {
                self.expression_into(value, &Dest::Return);
            }),
            // What a callback writes reads none of the parameters, which its caller hands none
            // of: they are neither taken apart nor dropped.
            FunctionBody::Made(made) => self.collect(|| {
                let value = made();
                self.push(self.js.ret(Some(value)));
            }),
        };
        body.splice(0..0, storage);
        self.leave_function();
        // A body whose value diverges ends in a call that never returns, which TypeScript does
        // not follow out of nested `try` blocks.
        let diverging = match returned_value {
            Some(value) => diverges(value),
            None => false,
        };
        if diverging
            && !matches!(
                body.last(),
                Some(Statement::ReturnStatement(_) | Statement::ThrowStatement(_))
            )
        {
            body.push(
                self.js.ret(Some(
                    self.js
                        .call(self.runtime_member(RuntimeValue::Never, "unreachable"), []),
                )),
            );
        }
        JsFunction {
            type_params: self.generic_type_params(function, parent, unresolved.len()),
            params,
            return_type: if made {
                self.js.ty_unknown()
            } else if let Type::Reference { pointee, .. } = &function.output
                && returns_addressed
            {
                self.addressed_type(pointee)
            } else if let Type::Reference { pointee, .. } = &function.output
                && self.addressed_reference(&function.output)
            {
                // What its callers take as the value.
                self.compile_type(pointee)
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
        let overload = self.fixed_overload(function, None);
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
        let mut statements: Vec<Statement<'a>> = overload
            .map(|overload| {
                self.js
                    .function_overload(&name.binding, visibility, overload)
            })
            .into_iter()
            .collect();
        statements.push(self.js.function_decl(&name.binding, visibility, generated));
        statements.extend(promised);
        statements
    }

    pub fn generate_impl_function(
        &self,
        function: &'ir Function,
        generics: &Generics,
        located_callables: bool,
    ) -> Vec<Statement<'a>> {
        let Some(name) = self.naming.symbols.get(&function.symbol) else {
            return Vec::new();
        };
        let visibility = if self.naming.exports.contains(&function.symbol) {
            Visibility::Exported
        } else {
            Visibility::Local
        };
        let overload = self.fixed_overload(function, Some(generics));
        let generated = self.function(function, Some(generics), located_callables);
        overload
            .map(|overload| {
                self.js
                    .function_overload(&name.binding, visibility, overload)
            })
            .into_iter()
            .chain(std::iter::once(self.js.function_decl(
                &name.binding,
                visibility,
                generated,
            )))
            .collect()
    }
}
