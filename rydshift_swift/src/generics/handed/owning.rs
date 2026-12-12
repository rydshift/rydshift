//! A value as the `Owning` a parameter taken as one is handed: a closure that owns a value with
//! glue moved in as itself, and a function, a closure that owns nothing or a borrow of one made
//! an `Owning` with nothing to drop.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use super::super::crossed::{Instantiation, Toward};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::owning::owning_of;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// `value`, of `ty`, as the `Owning` a parameter taken as one is handed, which the callee
    /// owns: a closure that owns a value with glue moves in as itself.
    pub(in crate::generics) fn owning_moved_in(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if crate::types::erased_assertion(ty) {
            return Some(value);
        }
        if self.module.is_owning(ty) {
            return Some(value);
        }
        if matches!(ty, Type::Reference { .. }) {
            return self.owning_through_borrow(value, ty, span, out);
        }
        if self.module.callable_signature(ty).is_none() {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        }
        // A function pointer's `Owning` is of the function it holds.
        if matches!(
            ty,
            Type::Function {
                captures: Captures::Pointer,
                ..
            }
        ) {
            return Some(crate::runtime::owning::owning_of_pointer(value));
        }
        self.owning_of_value(value, ty, span)
    }

    /// `function`, a function value of `ty` that owns nothing, as the `Owning` of it. One that
    /// takes a tuple is called by a closure written where it is handed: Swift's compiler crashes
    /// writing the thunk that hands a function value that takes one a pack's elements.
    fn owning_of_value(
        &mut self,
        function: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.called_signature(ty) else {
            return Some(owning_of(function));
        };
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        if !taken
            .iter()
            .any(|(_, param)| matches!(param, SwiftType::Tuple(parts) if !parts.is_empty()))
        {
            return Some(owning_of(function));
        }
        let handed = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        Some(owning_of(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(function.call(handed).tried()))],
        }))
    }

    /// `value`, a shared borrow of `held`, which is the value it borrows, as the `Owning` a borrow
    /// of a parameter taken as one is handed, which the callee only calls: taking the locations a
    /// call hands, which one that tracks nothing ignores.
    pub(super) fn owning_viewed(
        &mut self,
        value: SwiftExpression,
        held: &Type,
        (param, instantiation): (&GenericParamId, &Instantiation),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let owned = if self.module.is_owning(held) {
            value
        } else {
            self.owning_moved_in(value, held, span, out)?
        };
        if self.module.lends_place_to(param, instantiation) {
            return self.crossed_callable(
                owned,
                &Type::Parameter(param.clone()),
                (instantiation, Toward::Callee),
                true,
                span,
                out,
            );
        }
        if self.module.takes_locations(held) {
            return Some(owned);
        }
        self.located_callable(owned, held, span, out)
    }

    /// `value`, a borrow `borrow` of a function value, as an `Owning` with nothing to drop that
    /// calls the function through the borrow, as Rust's impls of the traits a closure meets for a
    /// reference to one do.
    fn owning_through_borrow(
        &mut self,
        value: SwiftExpression,
        borrow: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // A shared borrow is the value it borrows, and a `&mut` of an object of the runtime's is
        // the object; any other `&mut` is a `MutRef` of its place.
        let Type::Reference { mutable, pointee } = borrow else {
            self.module.error(
                span,
                "rydshift: borrowed callable lowering received a non-reference",
            );
            return None;
        };
        let held = &**pointee;
        let place = if *mutable && !mutable_reference_is_object(held) {
            value.member("value")
        } else {
            value
        };
        let Some((params, output)) = self.module.called_signature(held) else {
            self.module.error(
                span,
                "rydshift: an erased callable argument reached Swift lowering without a callable signature",
            );
            return None;
        };
        let target = if self.settled(&place) {
            place
        } else {
            self.spill(place, out)
        };
        if !self.module.is_owning(held) {
            return self.owning_of_value(target, held, span);
        }
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        // A callable generic code holds takes the locations generic code hands, which a call
        // through the borrow hands on.
        if matches!(held, Type::Parameter(_)) {
            taken.push((self.fresh("caller"), Runtime::Location.ty(Vec::new())));
            taken.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
        }
        let handed = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        Some(owning_of(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(
                target.member("call").call(handed).tried(),
            ))],
        }))
    }
}
