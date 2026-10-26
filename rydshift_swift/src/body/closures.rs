//! Closures, and calls of the values a closure or a function is. What a closure takes by value
//! is copied into a variable of its own where it is made; what it borrows it reads where it is,
//! which a Swift closure captures by reference.

use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Capture, Expression, ExpressionKind};
use rydshift_ir::item::Param;
use rydshift_ir::symbol::{LocalId, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::{Dest, Lowering};
use crate::index::Owner;
use crate::runtime::panic_type;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

impl<'ir> Lowering<'ir, '_> {
    /// A closure of `ty` with `params` and `body`, which takes `captures` by value.
    pub(crate) fn closure(
        &mut self,
        params: &'ir [Param],
        body: &'ir Expression,
        captures: &'ir [Capture],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Function { output, .. } = ty else {
            self.module
                .error(span, "rydshift: a closure of a type that is no function's");
            return None;
        };
        // The body reads its copy of what it takes through the local, which goes on being the
        // local's own outside it.
        let mut copies = Vec::new();
        for capture in captures {
            let value = self.value(&capture.value, out)?;
            let ty = self.ty(&capture.value.ty, span)?;
            let wanted = self
                .body
                .local(capture.local)
                .map_or_else(|| "captured".to_owned(), |declared| declared.name.clone());
            let name = self.fresh(&wanted);
            copies.push((capture.local, name.clone()));
            out.push(if self.copy_variable(capture.local) {
                Statement::Var {
                    name,
                    ty: Some(ty),
                    value: Some(value),
                }
            } else {
                Statement::Let {
                    name,
                    ty: Some(ty),
                    value: Some(value),
                }
            });
        }
        let previous: Vec<(LocalId, Option<String>)> = copies
            .into_iter()
            .map(|(local, name)| (local, self.rename(local, name)))
            .collect();
        // Its body leaves none of the scopes or the loops of the code around it.
        let drops = std::mem::take(&mut self.drops);
        let targets = std::mem::take(&mut self.targets);
        let lowered = self.closure_body(params, body, output, span);
        self.drops = drops;
        self.targets = targets;
        for (local, name) in previous.into_iter().rev() {
            self.restore(local, name);
        }
        lowered
    }

    fn closure_body(
        &mut self,
        params: &'ir [Param],
        body: &'ir Expression,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut statements = Vec::new();
        let mut swift_params = Vec::new();
        let mut owned = Vec::new();
        for param in params {
            let (name, bound) = self.param_binding(param)?;
            swift_params.push((name, self.ty(&param.ty, param.span)?));
            statements.extend(bound);
            owned.push((param.local, self.local(param.local, param.span)?));
        }
        // What follows its value never runs: it returns, or never ends.
        let _ = self.owning(owned, span, &mut statements, |lowering, inner| {
            lowering.lower_into(body, &Dest::Return, inner)
        });
        Some(SwiftExpression::Closure {
            params: swift_params,
            throws: Some(panic_type()),
            output: self.ty(output, span)?,
            body: statements,
        })
    }

    /// A call of the value `callee` is with `arguments`: of what it borrows, where a borrow of
    /// one is called.
    pub(crate) fn call_value(
        &mut self,
        callee: &'ir Expression,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let called = if let ExpressionKind::Borrow { place, .. } = &callee.kind {
            place.as_ref()
        } else {
            callee
        };
        if let Type::Parameter(param) = called.ty.peel_references()
            && !self.module.is_erased(param)
        {
            return self
                .module
                .unsupported(Some(span), "a call of a value of a type parameter");
        }
        let mut values = self
            .operands(std::iter::once(called).chain(arguments), out)?
            .into_iter();
        let Some(function) = values.next() else {
            self.module.error(span, "rydshift: a call of no value");
            return None;
        };
        // A `&mut` of a function is its place.
        let function = if let Type::Reference {
            mutable: true,
            pointee,
        } = &called.ty
            && !changed_in_place(pointee)
        {
            function.member("value")
        } else {
            function
        };
        Some(function.call(values.collect()).tried())
    }

    /// The function `call` names as a value: a function of the crate's that is not generic.
    pub(crate) fn function_value(&mut self, call: &Call, span: SpanId) -> Option<SwiftExpression> {
        let CallItem::Function(symbol) = call.item else {
            return self
                .module
                .unsupported(Some(span), "a function of the standard library as a value");
        };
        self.named_function(symbol, span)
    }

    /// The function of the crate's `symbol` as a value, where it is not generic.
    pub(crate) fn named_function(
        &mut self,
        symbol: SymbolId,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let context = self.module.context;
        let Some((owner, function)) = context.index.function(symbol) else {
            return self
                .module
                .unsupported(Some(span), "a function of another crate as a value");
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
            Owner::Module | Owner::Inherent(_) if !generic => {
                let Some(path) = context.index.path(context.krate, symbol) else {
                    self.module
                        .error(span, "rydshift: a function with no path to it");
                    return None;
                };
                SwiftExpression::qualified(&path)
            }
            Owner::Module | Owner::Inherent(_) | Owner::TraitImpl(_) | Owner::Trait(_) => self
                .module
                .unsupported(Some(span), "this function as a value"),
        }
    }
}
