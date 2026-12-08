//! A function item or a closure made a function pointer: the runtime's `FnPointer`, the function
//! beside the address Rust compares and casts the pointer by. The address is the runtime's for
//! the function the pointer is made of, at the types it is instantiated at, so a function made a
//! pointer twice is one pointer however generic code holds it.

use rydshift_ir::call::Call;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::{GenericParamKind, Generics};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{CallerTracking, Captures, Cloning, Ty, Type, Tys};

use crate::body::Lowering;
use crate::index::Owner;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal};

/// The type parameters of `generics`, in order, as types.
fn type_parameters(generics: &Generics) -> impl Iterator<Item = Type> + '_ {
    generics
        .params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Type) && !param.id.is_self)
        .map(|param| Type::Parameter(param.id.clone()))
}

impl<'ir> Lowering<'ir, '_> {
    /// `value`, the function `operand` is, made the function pointer of `ty`.
    pub(super) fn function_pointer(
        &mut self,
        value: SwiftExpression,
        operand: &'ir Expression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let address = match self.pointed_function(operand) {
            Some((item, types)) => {
                let mut metatypes = Vec::new();
                for each in &types {
                    metatypes.push(SwiftExpression::Metatype(self.ty(each, span)?));
                }
                Runtime::FnAddresses.value().member("address").call(vec![
                    SwiftExpression::Literal(Literal::String(item)),
                    SwiftExpression::Array(metatypes),
                ])
            }
            // A value of a function item's type names no function of its own: its address is
            // the one its function value holds where the code that has it reads it.
            None => {
                let function = Type::Function {
                    params: Tys::new(function_params(ty)),
                    output: Ty::new(function_output(ty)),
                    captures: Captures::None,
                    cloning: Cloning::Shares,
                    caller: function_caller(ty),
                };
                self.function_address(value.clone(), &function, span)?
            }
        };
        Some(Runtime::FnPointer.value().call(vec![address, value]))
    }

    /// What names the function `operand` is, and the types it is instantiated at: an item of the
    /// crate's, a generic one at its arguments, a constructor at the types its signature names,
    /// and a closure where it is written, at the type parameters in scope there.
    fn pointed_function(&self, operand: &Expression) -> Option<(String, Vec<Type>)> {
        if let ExpressionKind::Item(symbol) = &operand.kind {
            return Some((format!("item {symbol:?}"), Vec::new()));
        }
        if let ExpressionKind::Function(Call {
            item,
            type_arguments,
            ..
        }) = &operand.kind
        {
            return Some((format!("function {item:?}"), type_arguments.clone()));
        }
        if let ExpressionKind::Constructor {
            symbol, variant, ..
        } = &operand.kind
        {
            let mut types = function_params(&operand.ty);
            types.push(function_output(&operand.ty));
            return Some((format!("constructor {symbol:?} {variant}"), types));
        }
        if !matches!(operand.kind, ExpressionKind::Closure { .. }) {
            return None;
        }
        let types = match self.module.context.index.function(self.item) {
            Some((owner, function)) => {
                let parent = match owner {
                    Owner::Module => None,
                    Owner::Inherent(implementation) | Owner::TraitImpl(implementation) => {
                        Some(&implementation.generics)
                    }
                    Owner::Trait(trait_item) => Some(&trait_item.generics),
                };
                parent
                    .into_iter()
                    .flat_map(type_parameters)
                    .chain(type_parameters(&function.generics))
                    .collect()
            }
            None => Vec::new(),
        };
        Some((format!("closure {:?}", operand.span), types))
    }
}

/// The parameters of the function type `ty`.
fn function_params(ty: &Type) -> Vec<Type> {
    if let Type::Function { params, .. } = ty {
        params.to_vec()
    } else {
        Vec::new()
    }
}

/// What the function type `ty` gives.
fn function_output(ty: &Type) -> Type {
    if let Type::Function { output, .. } = ty {
        output.as_ref().clone()
    } else {
        Type::Unit
    }
}

/// Whether the function type `ty` is handed its caller's location.
fn function_caller(ty: &Type) -> CallerTracking {
    if let Type::Function { caller, .. } = ty {
        *caller
    } else {
        CallerTracking::Own
    }
}

/// The function the function pointer of `ty` holds: one that takes what the pointer is called
/// with, and no location of a call, as a pointer to a `#[track_caller]` function hands it the
/// definition's.
pub(super) fn held_function(ty: &Type) -> Type {
    Type::Function {
        params: Tys::new(function_params(ty)),
        output: Ty::new(function_output(ty)),
        captures: Captures::None,
        cloning: Cloning::Shares,
        caller: function_caller(ty),
    }
}
