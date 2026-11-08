//! Coercions, and `?` (`tries.rs`).

mod tries;

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};
use rydshift_ir::types::{Captures, Type};

use super::Lowering;
use crate::host::future::PolledBy;
use crate::items::objects::ObjectMetadata;
use crate::items::objects::object_behind;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::runtime_future_output;

impl<'ir> Lowering<'ir, '_> {
    /// A tracked callable behind a trait object, whose shim supplies the line of the trait method.
    fn trait_object_callable(
        &mut self,
        function: SwiftExpression,
        ty: &Type,
        trait_id: StdTrait,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.callable_signature(ty) else {
            return self
                .module
                .unsupported(Some(span), "this value made into a `dyn Fn`");
        };
        let site = if trait_id == StdTrait::Fn {
            LibrarySite::FnCall
        } else if trait_id == StdTrait::FnMut {
            LibrarySite::FnMutCallMut
        } else if trait_id == StdTrait::FnOnce {
            LibrarySite::FnOnceCallOnce
        } else {
            return self
                .module
                .unsupported(Some(span), "a function object of a non-function trait");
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
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(crate::runtime::panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(function.call(arguments).tried()))],
        })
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
            // A box of an array as one of a slice is a box of a view of all of it; a slice's glue
            // drops nothing, so one of values with glue is refused.
            CoercionKind::Unsize
                if let (Type::Std(StdType::Box, held), Type::Std(StdType::Box, _)) =
                    (&operand.ty, ty)
                    && let Some(Type::Array { element, .. }) = held.first() =>
            {
                if self.module.has_glue(element, span)? {
                    return self.module.unsupported(
                        Some(span),
                        "a box of an array of values with a destructor as one of a slice",
                    );
                }
                let boxed = self.value(operand, out)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![
                    SwiftExpression::Whole(Box::new(boxed.member("value"))),
                ]))
            }
            CoercionKind::FunctionTraitObject { trait_id } => {
                self.function_object(operand, *trait_id, ty, span, out)
            }
            CoercionKind::RangeBounds { proof } => self.range_view(operand, proof, ty, span, out),
            CoercionKind::IntoIterator { proof } => {
                let value = self.value(operand, out)?;
                self.coerced_iterable(value, &operand.ty, ty, proof, span)
            }
            // A function, and a closure that captures nothing, is the function its pointer calls,
            // which owns nothing.
            CoercionKind::ReifyFunctionPointer | CoercionKind::ClosureFunctionPointer if !matches!(&operand.ty, Type::Function { captures, cloning, .. } if self.module.owning_closure(captures, *cloning)) => {
                self.value(operand, out)
            }
            CoercionKind::Unsize
            | CoercionKind::ReifyFunctionPointer
            | CoercionKind::ClosureFunctionPointer
            | CoercionKind::UnsafeFunctionPointer => {
                self.module.unsupported(Some(span), "this coercion")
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

    /// A box of a future, pinned or not, as one of a `dyn Future`, which is the runtime's future of
    /// what it gives: one of an async body or of what Swift awaits is one already, and one of the
    /// crate's moves out of its box into the runtime's future of it, in a box of its own.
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
        let Some(Type::Std(StdType::Box, held)) = unpinned else {
            return self
                .module
                .unsupported(Some(span), "a `dyn Future` of other than a box");
        };
        let Some(future) = held.first() else {
            self.module.error(span, "rydshift: a box of nothing");
            return None;
        };
        let value = self.value(operand, out)?;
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

    /// A box of, or a shared reference to, a function value as one of a `dyn Fn…`: the runtime's
    /// `Owning`, which a closure owning a value with glue is already, and a function or a closure
    /// that owns nothing is with nothing to drop. A box's value moves into the new box.
    fn function_object(
        &mut self,
        operand: &'ir Expression,
        trait_id: StdTrait,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut value = self.value(operand, out)?;
        if matches!(&operand.ty, Type::Function { caller, .. } if caller.tracks()) {
            value = self.trait_object_callable(value, &operand.ty, trait_id, span)?;
        }
        let (held, function) = match (&operand.ty, ty) {
            // A box of a function is its `Owning` already, and so is a `dyn Fn…` a reference
            // reaches, which a shared borrow of it is.
            (Type::Std(StdType::Box, _), Type::Std(StdType::Box, _))
            | (
                Type::Function {
                    captures: Captures::Unknown,
                    ..
                },
                Type::Reference { mutable: false, .. },
            ) => return Some(value),
            (
                Type::Reference {
                    mutable: false,
                    pointee,
                },
                Type::Reference { mutable: false, .. },
            ) => (Some(&**pointee), value),
            // A `&mut` of a function is its place, which the reference reads as an `Owning`.
            (
                Type::Reference {
                    mutable: true,
                    pointee,
                },
                Type::Reference {
                    mutable: true,
                    pointee: target,
                },
            ) => {
                if self.module.is_owning(pointee) {
                    return Some(value);
                }
                let held = self.fresh("function");
                let source = self.ty(pointee, span)?;
                return Some(Runtime::MutRef.value().member("unsized").call(vec![
                    value,
                    SwiftExpression::Closure {
                        params: vec![(held.clone(), source)],
                        throws: None,
                        output: self.ty(target, span)?,
                        body: vec![Statement::Return(Some(crate::runtime::owning_of(
                            SwiftExpression::Name(held),
                        )))],
                    },
                ]));
            }
            _ => {
                return self
                    .module
                    .unsupported(Some(span), "this coercion to a `dyn Fn`");
            }
        };
        let owning = held.is_some_and(|held| self.module.is_owning(held));
        let object = if owning {
            function
        } else {
            crate::runtime::owning_of(function)
        };
        Some(object)
    }
}
