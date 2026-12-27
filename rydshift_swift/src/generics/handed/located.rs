//! A function value that tracks nothing, as generic code that hands or takes the locations a call
//! reports holds it.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::body::addressed_references::{fixed, unplaced_slice};
use crate::items::recast::recast;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::passed::WrittenFor;

impl Lowering<'_, '_> {
    /// `value`, the `Owning` of a function value of `ty` that tracks nothing, as the one generic
    /// code takes, which is handed the locations a call hands and ignores them. It is adapted from
    /// `value`, so it drops it and its clone or copy is made of `value`'s.
    pub(in crate::generics) fn located_callable(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.located_callable_giving(value, (ty, WrittenFor::Own), &[], span, out)
    }

    /// The same, which gives what a function value of `ty` does as `gives` code holds it. `referred`
    /// says which of what it takes the callee declares a reference, which the standard library calls
    /// it with the value of.
    pub(in crate::generics) fn located_callable_giving(
        &mut self,
        value: SwiftExpression,
        (ty, gives): (&Type, WrittenFor),
        referred: &[bool],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.called_signature(ty) else {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        let target = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let adapted = self.fresh("adapted");
        let mut taken = Vec::new();
        let mut values = Vec::new();
        for (position, param) in params.iter().enumerate() {
            let name = self.fresh("argument");
            let read = referred.get(position).copied().unwrap_or_default();
            // One of no place was refused where the callable was handed on.
            let (ty, value) = match param {
                Type::Reference { pointee, .. }
                    if read && self.called_with_values && self.module.held_reference(param) =>
                {
                    let value = SwiftExpression::Name(name.clone());
                    let kept = if matches!(**pointee, Type::Slice(_)) {
                        unplaced_slice(value)
                    } else {
                        fixed(value)
                    };
                    (self.ty(pointee, span)?, kept)
                }
                _ => (self.ty(param, span)?, SwiftExpression::Name(name.clone())),
            };
            taken.push((name, ty));
            values.push(value);
        }
        taken.push((self.fresh("caller"), Runtime::Location.ty(Vec::new())));
        taken.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
        let own = self.ty(&output, span)?;
        let given = self
            .module
            .written_for(gives, || self.module.swift_type(&output, Some(span)))?;
        let signature = SwiftType::Function {
            params: taken.iter().map(|(_, ty)| ty.clone()).collect(),
            throws: Some(Box::new(crate::runtime::thrown::panic_type())),
            output: Box::new(given.clone()),
        };
        let called = SwiftExpression::name(&adapted)
            .member("call")
            .call(values)
            .tried();
        let body = if own == given {
            vec![Statement::Return(Some(called))]
        } else {
            let made = self.fresh("given");
            let crossed = recast(SwiftExpression::name(&made), &own, &given, &|_, _| false);
            vec![
                Statement::Let {
                    name: made.clone(),
                    ty: None,
                    value: Some(called),
                },
                Statement::Return(Some(crossed.unwrap_or(SwiftExpression::Name(made)))),
            ]
        };
        let function = SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: given,
            body,
        };
        let owning = self.module.owning_type(&params, &output, span)?;
        Some(
            target
                .member("adapted")
                .call(vec![SwiftExpression::Closure {
                    params: vec![(adapted, owning)],
                    throws: None,
                    output: signature,
                    body: vec![Statement::Return(Some(function))],
                }]),
        )
    }

    /// `value`, the `Owning` generic code holds of a function value of `ty` that tracks nothing,
    /// taking the locations a call reports, as its caller holds it: handed the library's location,
    /// which it ignores. It is adapted from `value`, so it drops it and its clone or copy is made of
    /// `value`'s.
    pub(in crate::generics) fn unlocated_callable(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.called_signature(ty) else {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        let target = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let adapted = self.fresh("adapted");
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let library = || Runtime::Location.value().member("libraryCall");
        let arguments = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .chain([library(), library()])
            .collect();
        let given = self.ty(&output, span)?;
        let signature = SwiftType::Function {
            params: taken.iter().map(|(_, ty)| ty.clone()).collect(),
            throws: Some(Box::new(crate::runtime::thrown::panic_type())),
            output: Box::new(given.clone()),
        };
        let function = SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: given,
            body: vec![Statement::Return(Some(
                SwiftExpression::name(&adapted)
                    .member("call")
                    .call(arguments)
                    .tried(),
            ))],
        };
        let located = self.module.located_owning_type(&params, &output, span)?;
        Some(
            target
                .member("adapted")
                .call(vec![SwiftExpression::Closure {
                    params: vec![(adapted, located)],
                    throws: None,
                    output: signature,
                    body: vec![Statement::Return(Some(function))],
                }]),
        )
    }

    /// `value`, a callable of `ty` the code being written holds, as a caller that hands it no
    /// locations calls it: where it takes them, handed the library's, as the standard library's
    /// own call of it reports.
    pub(crate) fn called_by_library(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !self.module.takes_locations(ty) {
            return Some(value);
        }
        if self.module.is_owning(ty) {
            return self.unlocated_callable(value, ty, span, out);
        }
        let Some((params, output)) = self.module.called_signature(ty) else {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        let target = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let library = || Runtime::Location.value().member("libraryCall");
        let arguments = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .chain([library(), library()])
            .collect();
        let given = self.ty(&output, span)?;
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: given,
            body: vec![Statement::Return(Some(target.call(arguments).tried()))],
        })
    }

    /// `value`, a function value of `ty`, as generic code that takes a type parameter as a
    /// function holds it: its `Owning`, handed the locations a call hands, which one that
    /// tracks nothing ignores.
    pub(crate) fn handed_function(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let owned = self.owning_moved_in(value, ty, span, out)?;
        self.handed_owning(owned, ty, span, out)
    }

    /// `owned`, the `Owning` of a function value of `ty`, as `handed_function` hands it: a box
    /// of a function is the function's `Owning` already.
    pub(crate) fn handed_owning(
        &mut self,
        owned: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if self.module.takes_locations(ty) {
            return Some(owned);
        }
        self.located_callable(owned, ty, span, out)
    }
}
