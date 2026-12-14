//! Coercions, and `?` (`tries.rs`).

mod functions;
mod pointers;
mod slices;
mod tries;

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};
use rydshift_ir::types::Type;

use super::Lowering;
use crate::host::future::PolledBy;
use crate::items::objects::ObjectMetadata;
use crate::items::objects::object_behind;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::{mutable_reference_is_object, runtime_future_output};

impl<'ir> Lowering<'ir, '_> {
    /// A callable that takes the caller's locations, a `#[track_caller]` closure or one generic
    /// code is handed, behind a trait object: its vtable's shim hands it the line of the trait's
    /// method. `value_ty` is the callable's type, or a box of or a borrow of it; an `Owning` of
    /// one keeps what it drops.
    pub(crate) fn trait_object_callable(
        &mut self,
        function: SwiftExpression,
        value_ty: &Type,
        trait_id: StdTrait,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let viewed = value_ty.peel_references();
        let held = match viewed {
            Type::Std(StdType::Box, held) => held.first().unwrap_or(viewed),
            other => other,
        };
        // What becomes a `dyn Fn` is a function or a closure, which stable Rust lets nothing else
        // implement.
        let Some((params, output)) = self.module.callable_signature(held) else {
            self.module.error(
                span,
                "rydshift: a `dyn Fn` made of what is no function or closure",
            );
            return None;
        };
        let site = if trait_id == StdTrait::Fn {
            LibrarySite::FnCall
        } else if trait_id == StdTrait::FnMut {
            LibrarySite::FnMutCallMut
        } else if trait_id == StdTrait::FnOnce {
            LibrarySite::FnOnceCallOnce
        } else {
            self.module.error(
                span,
                "rydshift: a function object of a trait that is no `Fn` trait",
            );
            return None;
        };
        let owning = self.module.is_owning(viewed);
        // The shim and what it drops read one value.
        let function = if self.settled(&function) {
            function
        } else {
            self.spill(function, out)
        };
        let mut taken = Vec::new();
        for param in &params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let mut arguments: Vec<_> = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        let location =
            self.caller_location(CallerLocation::Std(StdPanicSite::Library(site)), span)?;
        arguments.push(location.clone());
        arguments.push(location);
        let called = if owning {
            function.clone().member("call")
        } else {
            function.clone()
        };
        let shim = SwiftExpression::Closure {
            params: taken,
            throws: Some(crate::runtime::thrown::panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(called.call(arguments).tried()))],
        };
        if !owning {
            return Some(shim);
        }
        // A borrow drops nothing of what it reaches.
        if let Type::Reference { .. } = value_ty {
            return Some(crate::runtime::owning::owning_of(shim));
        }
        Some(Runtime::Owning.value().call_with(vec![
            Argument {
                label: None,
                value: shim,
            },
            Argument {
                label: Some("drop".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(crate::runtime::thrown::panics()),
                    output: crate::swift::Type::unit(),
                    body: vec![Statement::Expression(
                        function.member("drop").call(Vec::new()).tried(),
                    )],
                },
            },
        ]))
    }

    pub(crate) fn coerce(
        &mut self,
        kind: &'ir CoercionKind,
        operand: &'ir Expression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match kind {
            CoercionKind::TraitObject {
                trait_id: TraitId::Std(StdTrait::Future),
                proof,
                ..
            } => self.future_object(operand, proof, ty, span, out),
            CoercionKind::TraitObject {
                trait_id:
                    TraitId::Std(
                        StdTrait::Iterator
                        | StdTrait::DoubleEndedIterator
                        | StdTrait::ExactSizeIterator,
                    ),
                proof,
                ..
            } => self.iterator_object(operand, proof, ty, span, out),
            CoercionKind::TraitObject {
                proof,
                layout,
                owned,
                ..
            } => self.trait_object(
                operand,
                proof,
                ObjectMetadata {
                    layout: *layout,
                    owned: owned.as_ref(),
                },
                ty,
                span,
                out,
            ),
            CoercionKind::TraitObjectUpcast { proof } => {
                self.upcast_object(operand, proof, ty, span, out)
            }
            // What changes only lifetimes, as the one an object is bounded by inside a struct
            // that holds it, is the same value.
            CoercionKind::Unsize if operand.ty == *ty => self.value(operand, out),
            // An object of the same trait with other auto traits is the same object.
            CoercionKind::Unsize
                if let (Some(source), Some(target)) =
                    (object_behind(&operand.ty), object_behind(ty))
                    && source == target =>
            {
                self.value(operand, out)
            }
            // A shared borrow of an array as a slice is a view of all of it.
            CoercionKind::Unsize
                if matches!(
                    &operand.ty,
                    Type::Reference { mutable: false, pointee } if matches!(**pointee, Type::Array { .. })
                ) =>
            {
                let array = self.value(operand, out)?;
                Some(SwiftExpression::Whole(Box::new(array)))
            }
            // A mutable borrow of an array as a slice is a window of all of it.
            CoercionKind::Unsize
                if let Type::Reference {
                    mutable: true,
                    pointee,
                } = &operand.ty
                    && matches!(**pointee, Type::Array { .. }) =>
            {
                let array = self.value(operand, out)?;
                self.mutable_slice(array, pointee, span)
            }
            // A box of an array as one of a slice is a box of a view of all of it. The box's glue
            // drops every element of the view where they have glue.
            CoercionKind::Unsize
                if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, _)) =
                    (&operand.ty, ty)
                    && let Some(Type::Array { .. }) = held.first() =>
            {
                let boxed = self.value(operand, out)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![
                    SwiftExpression::Whole(Box::new(boxed.member("value"))),
                ]))
            }
            // An array behind pointers and cells as a slice (`slices.rs`).
            CoercionKind::Unsize if slices::unsized_to_slice(&operand.ty, ty) => {
                let value = self.value(operand, out)?;
                self.slice_unsized(value, &operand.ty, ty, span)
            }
            CoercionKind::FunctionTraitObject { trait_id } => {
                self.function_object(operand, *trait_id, ty, span, out)
            }
            CoercionKind::RangeBounds { proof } => self.range_view(operand, proof, ty, span, out),
            CoercionKind::IntoIterator { proof, .. } => {
                let value = self.value(operand, out)?;
                self.coerced_iterable(value, &operand.ty, ty, proof, span)
            }
            // A function, and a closure that captures nothing, is the function its pointer calls,
            // which owns nothing.
            CoercionKind::ReifyFunctionPointer { .. }
            | CoercionKind::ClosureFunctionPointer { .. }
                if !matches!(&operand.ty, Type::Function { captures, cloning, .. } if self.module.owning_closure(captures, *cloning)) =>
            {
                let value = self.value(operand, out)?;
                let value = self.closure_held(value, &pointers::held_function(ty), span, out)?;
                self.function_pointer(value, operand, ty, span)
            }
            // Swift's function representation does not distinguish whether calling it requires
            // an unsafe block in Rust.
            CoercionKind::UnsafeFunctionPointer => self.value(operand, out),
            CoercionKind::ReferencePointer { within } => {
                self.reference_pointer(operand, *within, span, out)
            }
            CoercionKind::Relocated(storage) => {
                let value = self.value(operand, out)?;
                let value = if self.settled(&value) {
                    value
                } else {
                    self.spill(value, out)
                };
                self.relocated(value, &operand.ty, storage, span)
            }
            CoercionKind::PointerReference { check } => {
                self.pointer_reference(operand, check.as_ref(), ty, span, out)
            }
            // A function pointer is handed as the function it holds.
            CoercionKind::PointerFunction => Some(self.value(operand, out)?.member("function")),
            // Stable Rust unsizes an array to a slice and a value to a trait object, each above,
            // and reifies only what owns nothing.
            CoercionKind::Unsize
            | CoercionKind::ReifyFunctionPointer { .. }
            | CoercionKind::ClosureFunctionPointer { .. } => {
                self.module.error(
                    span,
                    "rydshift: an unsizing coercion of what is no array behind a pointer, or a reified function that owns what it captures",
                );
                None
            }
        }
    }

    /// `operand`, which the standard library takes as `impl RangeBounds`, as the runtime's
    /// `RangeView`, which asks the impl `proof` selects for each end when the library reads it,
    /// as Rust's does. A range with glue is handed its drop for the consumer to run after reading
    /// both ends and before checking them.
    fn range_view(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let witness = self.module.witness_type(proof, span)?;
        let value = self.value(operand, out)?;
        let mut arguments = vec![value, SwiftExpression::Metatype(witness)];
        if self.module.has_glue(&operand.ty, span)? {
            arguments.push(self.module.dropping_closure(&operand.ty, span)?);
        }
        Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(arguments))
    }

    /// A future behind a box or reference, pinned or not, as a `dyn Future`, which is the runtime's
    /// future of what it gives. A box owns and drops it, a mutable reference polls its original
    /// place, and a shared reference is only observed, since valid Rust cannot poll one.
    fn future_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let unpinned = if let Type::Std(StdType::Pin, arguments) = &operand.ty {
            arguments.first()
        } else {
            Some(&operand.ty)
        };
        let value = self.value(operand, out)?;
        if let Some(Type::Reference {
            mutable: true,
            pointee,
        }) = unpinned
        {
            let future = self.future_argument(
                value,
                pointee,
                std::slice::from_ref(proof),
                PolledBy::Lent,
                span,
            )?;
            let target = if let Type::Std(StdType::Pin, arguments) = ty {
                arguments.first()
            } else {
                Some(ty)
            };
            let Some(Type::Reference {
                mutable: true,
                pointee: target,
            }) = target
            else {
                self.module.error(
                    span,
                    "rydshift: a borrowed future object without a mutable-reference target",
                );
                return None;
            };
            // A `&mut` of an object is the object; of anything else, its `MutRef`.
            if mutable_reference_is_object(target) {
                return Some(future);
            }
            return self.lent_object_reference(future, target, span);
        }
        if matches!(unpinned, Some(Type::Reference { mutable: false, .. })) {
            return Some(
                SwiftExpression::TypeName(self.ty(ty, span)?)
                    .member("observing")
                    .call(vec![value]),
            );
        }
        if let Some(Type::Std(StdType::Rc | StdType::Weak, held)) = unpinned {
            return self.future_object_shared(value, held, proof, ty, span);
        }
        let Some(Type::Std(StdType::Box, held)) = unpinned else {
            self.module.error(
                span,
                "rydshift: a future-object coercion outside a box, shared pointer or reference",
            );
            return None;
        };
        let Some(future) = held.first() else {
            self.module.error(span, "rydshift: a box of nothing");
            return None;
        };
        if runtime_future_output(future).is_some() {
            return Some(value);
        }
        let polled = self.future_argument(
            value.member("value"),
            future,
            std::slice::from_ref(proof),
            PolledBy::Boxed,
            span,
        )?;
        Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![polled]))
    }

    /// `value`, an `Rc` of `held`, a future or a `RefCell` of one, pinned or not, as one of a
    /// `dyn Future`: the same allocation and counts, whose object polls the value in its place
    /// there and drops it with the allocation, and a cell's the same borrows.
    fn future_object_shared(
        &mut self,
        value: SwiftExpression,
        held: &[Type],
        proof: &Proof,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let target = if let Type::Std(StdType::Pin, arguments) = ty {
            arguments.first()
        } else {
            Some(ty)
        };
        let (Some(future), Some(Type::Std(StdType::Rc | StdType::Weak, objects))) =
            (held.first(), target)
        else {
            self.module.error(
                span,
                "rydshift: a shared pointer to a future coerced to another kind of pointer",
            );
            return None;
        };
        let Some(object_type) = objects.first() else {
            self.module.error(
                span,
                "rydshift: a shared pointer to a future object without its object type",
            );
            return None;
        };
        let making = self.future_making(future, object_type, proof, span)?;
        Some(value.member("unsized").call(vec![making]))
    }

    /// The closure that makes the object of `object_type` of the `MutRef` of the place a value
    /// of `held` is in: a future's object, or a cell of one made of the cell of the future.
    fn future_making(
        &mut self,
        held: &Type,
        object_type: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let place = self.fresh("place");
        let object =
            if let (Type::Std(StdType::RefCell, cells), Type::Std(StdType::RefCell, objects)) =
                (held, object_type)
                && let (Some(future), Some(object)) = (cells.first(), objects.first())
            {
                let inner = self.future_making(future, object, proof, span)?;
                SwiftExpression::name(&place)
                    .member("value")
                    .member("unsized")
                    .call(vec![inner])
            } else if runtime_future_output(held).is_some() {
                // A future of an async body is the runtime's future already, which the place holds.
                SwiftExpression::name(&place).member("value")
            } else {
                self.future_argument(
                    SwiftExpression::name(&place),
                    held,
                    std::slice::from_ref(proof),
                    PolledBy::Placed,
                    span,
                )?
            };
        Some(SwiftExpression::Closure {
            params: vec![(place, Runtime::MutRef.ty(vec![self.ty(held, span)?]))],
            throws: None,
            output: self.ty(object_type, span)?,
            body: vec![Statement::Return(Some(object))],
        })
    }
}
