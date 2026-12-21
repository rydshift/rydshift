//! A function made a value: one of the program's, or a closure's function, as Swift calls it.

use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::Lowering;
use crate::body::addressed_references::signatures::Slot;
use crate::index::Owner;
use crate::items::inout::{handed, takes_inout};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// The function of the crate's `call` names as a value of `ty`.
    pub(crate) fn function_value(
        &mut self,
        call: &'ir Call,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let CallItem::Function(symbol) = call.item else {
            self.module.error(
                span,
                "rydshift: a standard-library function value reached Swift lowering without its resolver closure",
            );
            return None;
        };
        self.function_of(symbol, Some((call, ty)), span)
    }

    /// The function of the crate's `symbol` as a value, where it is not generic.
    pub(crate) fn named_function(
        &mut self,
        symbol: SymbolId,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.function_of(symbol, None, span)
    }

    /// The function of the crate's `symbol` as a value: its path, or, where it or its impl is
    /// generic, a closure of a type that hands it what a call chooses, the two beside each other.
    pub(super) fn function_of(
        &mut self,
        symbol: SymbolId,
        call: Option<(&'ir Call, &Type)>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let context = self.module.context;
        let Some((owner, function)) = context.index.function(symbol) else {
            self.module.error(
                span,
                "rydshift: a function value reached Swift lowering without its indexed definition",
            );
            return None;
        };
        let impl_generic = matches!(owner, Owner::Inherent(implementation)
            if !implementation.generics.params.is_empty());
        let generic = impl_generic
            || function
                .generics
                .params
                .iter()
                .any(|param| !param.id.is_self);
        match owner {
            Owner::Inherent(implementation)
                if self.module.specializes(implementation) && generic =>
            {
                if let Some((call, ty)) = call {
                    self.generic_function_value(symbol, call, ty, span)
                } else {
                    self.module.error(
                        span,
                        "rydshift: a generic or trait function value reached Swift lowering without its call metadata",
                    );
                    None
                }
            }
            // A specialized impl's extension is named at the concrete type it extends.
            Owner::Inherent(implementation) if self.module.specializes(implementation) => {
                let name = self.symbol_name(symbol, span)?;
                let callee = SwiftExpression::TypeName(self.ty(&implementation.self_ty, span)?)
                    .member(&name);
                self.plain_function_value(function, callee, call.map(|(call, _)| call), span)
            }
            Owner::Module | Owner::Inherent(_) if !generic => {
                let Some(path) = context.index.path(context.krate, symbol) else {
                    self.module
                        .error(span, "rydshift: a function with no path to it");
                    return None;
                };
                let path = SwiftExpression::qualified(&path)?;
                self.plain_function_value(function, path, call.map(|(call, _)| call), span)
            }
            Owner::Module | Owner::Inherent(_) if let Some((call, ty)) = call => {
                self.generic_function_value(symbol, call, ty, span)
            }
            Owner::Module | Owner::Inherent(_) | Owner::TraitImpl(_) | Owner::Trait(_) => {
                self.module.error(
                    span,
                    "rydshift: a generic or trait function value reached Swift lowering without its call metadata",
                );
                None
            }
        }
    }

    /// A non-generic function as a value, wrapping it where its Swift parameters differ from
    /// Rust's function value, where it tracks its caller, or where it is the main actor's, whose
    /// name alone Swift converts to no function type that does not say so.
    pub(super) fn plain_function_value(
        &mut self,
        function: &'ir Function,
        callee: SwiftExpression,
        call: Option<&'ir Call>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // Code calling a function as a value hands and takes addressed references as their type
        // writes them: the `MutRef` of a value Swift holds by value, which a function that holds
        // it as the value reads, and the elements of a slice, which have no address there.
        let slot = |ty: &Type, slot: Slot| {
            if self.module.held_reference(ty) {
                (!self.module.signature_ref(function, slot, ty)).then_some(Adapted::Valued)
            } else {
                self.module
                    .addressed_parameter(function, ty)
                    .then_some(Adapted::Slice)
            }
        };
        let adapted_output = slot(&function.output, Slot::Output);
        let adapted_params: Vec<Option<Adapted>> = function
            .parameter_types()
            .iter()
            .enumerate()
            .map(|(position, ty)| slot(ty, Slot::Parameter(position)))
            .collect();
        let addresses = adapted_output.is_some() || adapted_params.iter().any(Option::is_some);
        if !function.caller.tracks()
            && !takes_inout(self.module.context, function)
            && !self.module.context.main_actor.runs_on_main(function.symbol)
            && !addresses
        {
            let params: Vec<Type> = function
                .parameter_types()
                .into_iter()
                .map(std::borrow::Cow::into_owned)
                .collect();
            let ty = self
                .module
                .function_type(&params, &function.output, Some(span))?;
            return Some(SwiftExpression::FunctionValue {
                value: Box::new(callee),
                ty,
            });
        }
        let mut params = Vec::new();
        let mut arguments = Vec::new();
        for (position, ty) in function.parameter_types().into_iter().enumerate() {
            let name = self.fresh("argument");
            params.push((name.clone(), self.ty(&ty, span)?));
            let argument = match (ty.as_ref(), adapted_params.get(position).copied().flatten()) {
                (_, Some(Adapted::Valued)) => SwiftExpression::Name(name).member("value"),
                (Type::Reference { pointee, .. }, Some(Adapted::Slice)) => {
                    self.unplaced(pointee, span);
                    crate::body::addressed_references::unplaced_slice(SwiftExpression::Name(name))
                }
                (_, Some(Adapted::Slice) | None) => SwiftExpression::Name(name),
            };
            arguments.push(handed(self.module.context, function, position, argument));
        }
        if function.caller.tracks() {
            let Some(call) = call else {
                self.module.error(
                    span,
                    "rydshift: a tracked function value reached Swift lowering without its reified call",
                );
                return None;
            };
            let Some(caller) = call.caller else {
                self.module.error(
                    span,
                    "rydshift: a `#[track_caller]` function as a value without its caller location",
                );
                return None;
            };
            if caller == rydshift_ir::symbol::CallerLocation::Handed {
                params.push((self.fresh("call_site"), Runtime::Location.ty(Vec::new())));
                params.push((self.caller.clone(), Runtime::Location.ty(Vec::new())));
                arguments.push(SwiftExpression::Name(self.caller.clone()));
            } else {
                arguments.push(self.caller_location(caller, span)?);
            }
        }
        Some(SwiftExpression::Closure {
            params,
            throws: Some(panics()),
            output: self.ty(&function.output, span)?,
            body: vec![Statement::Return(Some(
                match (adapted_output, &function.output) {
                    (Some(Adapted::Slice), _) => callee.call(arguments).member("shared").tried(),
                    (Some(Adapted::Valued), Type::Reference { pointee, .. }) => {
                        self.unplaced(pointee, span);
                        Runtime::RawPointers
                            .value()
                            .member("fixed")
                            .call(vec![callee.call(arguments).tried()])
                    }
                    (Some(Adapted::Valued) | None, _) => callee.call(arguments).tried(),
                },
            ))],
        })
    }
}

/// How a function called as a value is adapted at an addressed reference it takes or gives.
#[derive(Clone, Copy)]
enum Adapted {
    /// Written as a `MutRef`, which the function holds as the value.
    Valued,
    /// A slice whose elements the function keeps where they lie, written as the elements.
    Slice,
}
