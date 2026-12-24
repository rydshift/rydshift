//! Explicit type arguments of calls to functions of the crate, and the const arguments a call
//! hands.

use std::collections::HashMap;

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::{Call, ConstArgument, Proof, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind};
use rydshift_ir::places::boxed_pointer;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::super::TsCodegen;
use super::super::super::index::FunctionDeclaration;
use super::super::super::items::projections::collect_projections;
use super::super::super::runtime::types::RuntimeType;

/// The type parameters of what `callee` is declared in, then its own.
fn type_parameters<'ir>(
    callee: &FunctionDeclaration<'ir>,
) -> impl Iterator<Item = &'ir GenericParam> {
    callee
        .parent_generics
        .into_iter()
        .flat_map(|generics| &generics.params)
        .chain(&callee.function.generics.params)
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
}

/// What `call` gives `parameter`, a type parameter of `callee` or of what it is declared in.
fn type_argument<'call>(
    call: &'call Call,
    callee: &FunctionDeclaration<'_>,
    parameter: &GenericParamId,
) -> Option<&'call Type> {
    type_parameters(callee)
        .position(|param| param.id == *parameter)
        .and_then(|position| call.type_arguments.get(position))
}

impl<'a> TsCodegen<'_, 'a> {
    /// The type arguments a call writes out, of a callee that takes `given` and gives `output`
    /// here: those of its type parameters, then those of the associated types it declares a
    /// type parameter for, each what the call's own types, which rustc normalizes, show it is, and
    /// the nested types of each bound that has some, as its proof gives them. A call that cannot
    /// show one leaves them all to inference.
    pub(crate) fn explicit_type_arguments<'t>(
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
        let instantiated = |ty: &Type| {
            ty.with_parameters(&|parameter| type_argument(call, &declaration, parameter).cloned())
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
                let key = self.projection_key(&instantiated(projection));
                // A type of a value of a type generic over types of its own that no impl the call
                // proves gives, as what the standard library makes of it, is any type of its
                // arguments.
                if self.is_family(projection) {
                    return Some(
                        self.family_argument(&key, &call.proofs)
                            .unwrap_or_else(|| self.runtime_type(RuntimeType::TypeLambda)),
                    );
                }
                shown
                    .get(&key)
                    .cloned()
                    .or_else(|| self.proved_argument(&key, &call.proofs))
                    .or_else(|| self.held_target(&key))
                    .map(|value| self.generic_argument_type(&value))
            })
            .collect();
        let Some(associated) = associated else {
            return Vec::new();
        };
        let Some(nested) = self.nested_arguments(
            parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&function.generics.bounds),
            |bound| bound.map_types(instantiated),
            &call.proofs,
        ) else {
            return Vec::new();
        };
        // An object with a function supertrait is handed as the function it holds.
        let handed = self.callable_object_arguments(
            (&call.type_arguments, &call.proofs),
            parent,
            &function.generics,
        );
        type_parameters(&declaration)
            .zip(handed.iter())
            .map(|(param, argument)| {
                let parameter = Type::Parameter(param.id.clone());
                let callable = self
                    .callable_parameter_type(&parameter, parent, &function.generics)
                    .is_some();
                match argument {
                    Type::Reference { .. } if callable => {
                        self.generic_argument_type(argument.peel_references())
                    }
                    _ => self
                        .witnessed_argument_type((Some(&parameter), argument), &call.proofs)
                        .unwrap_or_else(|| self.generic_argument_type(argument)),
                }
            })
            .chain(associated)
            .chain(nested)
            .collect()
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// What a call hands the parameter that stands for `key`, an associated type generic over
    /// types of its own: the caller's own parameter for it, or the interface of the value the impl
    /// one of `proofs` proves gives it.
    pub(crate) fn family_argument(&self, key: &Type, proofs: &[Proof]) -> Option<TSType<'a>> {
        if let Some(name) = self.projection_names.borrow().get(key) {
            return Some(self.js.ty_ref(name, Vec::new()));
        }
        let key = self.proved(key, proofs);
        if let Some(name) = self.projection_names.borrow().get(&key) {
            return Some(self.js.ty_ref(name, Vec::new()));
        }
        // The type itself, or a type of its value, which is of the impl of that type.
        let (inner, path) = self.family_path(&key)?;
        let Type::Projection {
            associated: inner_associated,
            ..
        } = &inner
        else {
            return None;
        };
        self.proved_lambda(proof_of(self, &inner, proofs)?, inner_associated, &path)
    }

    /// What a call hands the parameter that stands for `key`, which the types it is handed do not
    /// show: what the impls `proofs` prove give it, where that names no projection left.
    pub(crate) fn proved_argument(&self, key: &Type, proofs: &[Proof]) -> Option<Type> {
        // What no proof shows, at types that select an impl, is what that impl gives.
        let proved = self.concrete_projections(&self.proved(key, proofs));
        let mut left = Vec::new();
        collect_projections(&proved, &mut left);
        left.retain(|projection| {
            !self
                .projection_names
                .borrow()
                .contains_key(&self.projection_key(projection))
        });
        left.is_empty().then_some(proved)
    }

    /// What `key` is where it is the `Deref::Target` of a pointer held as a `Ref`, from which
    /// inference would take what the pointer refers to for the pointer.
    fn held_target(&self, key: &Type) -> Option<Type> {
        let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(StdAssociatedType::Target),
        } = key
        else {
            return None;
        };
        let pointer = &trait_ref.self_ty;
        if self.celled_box_type(pointer) {
            return match boxed_pointer(pointer)? {
                Type::Std(_, held) => held.first().cloned(),
                _ => None,
            };
        }
        let Type::Std(StdType::Pin, pinned) = pointer else {
            return None;
        };
        let reference = pinned.first()?;
        match reference {
            Type::Reference { pointee, .. } if self.addressed_reference(reference) => {
                Some(pointee.as_ref().clone())
            }
            _ => None,
        }
    }

    /// `ty` with each projection whose bound one of `proofs` proves by an impl of the crate's
    /// written as the value the impl gives it, inner projections first. One of a type generic over
    /// types of its own that `ty` names as a parameter, with no arguments, stays.
    fn proved(&self, ty: &Type, proofs: &[Proof]) -> Type {
        ty.replaced(&|part| {
            let Type::Projection {
                trait_ref,
                associated,
            } = part
            else {
                return None;
            };
            let inner = Type::Projection {
                trait_ref: Box::new(trait_ref.map_types(|held: &Type| self.proved(held, proofs))),
                associated: associated.clone(),
            };
            if let Type::Projection {
                trait_ref: inner_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::Output),
            } = &inner
                && inner_ref.trait_id == TraitId::Std(StdTrait::Future)
                && let Type::Std(StdType::Future, output) = inner_ref.self_ty.peel_references()
                && let Some(output) = output.first()
            {
                return Some(output.clone());
            }
            let value =
                proof_of(self, &inner, proofs).and_then(|proof| self.proved_value(proof, &inner));
            Some(value.unwrap_or(inner))
        })
    }
}

/// The proof among `proofs`, or those they hold, of the bound `projection` projects.
fn proof_of<'p>(
    codegen: &TsCodegen<'_, '_>,
    projection: &Type,
    proofs: &'p [Proof],
) -> Option<&'p Proof> {
    let Type::Projection { associated, .. } = projection else {
        return None;
    };
    let key = codegen.projection_key(projection);
    let mut pending: Vec<&Proof> = proofs.iter().collect();
    while let Some(proof) = pending.pop() {
        let proved = codegen.projection_key(&Type::Projection {
            trait_ref: Box::new(proof.trait_ref.clone()),
            associated: associated.clone(),
        });
        if proved == key {
            return Some(proof);
        }
        pending.extend(proof.nested.iter().chain(&proof.supertraits));
    }
    None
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
            | Type::RawPointer { .. }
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
