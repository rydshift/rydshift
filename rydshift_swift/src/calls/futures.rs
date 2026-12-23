//! What async code calls of the standard library: a future as itself, polled by the runtime's or
//! by the crate's impl, a pin of what Swift never moves, and the context and the waker a poll
//! hands on.

use rydshift_ir::call::{Call, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use crate::body::Lowering;
use crate::body::addressed_references::pins::PinnedPlace;
use crate::runtime::{Runtime, Wakers};
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::{mutable_reference_is_object, runtime_future_output};

/// The object of a trait of the crate's that `ty`, what a poll's proof is of, is or pins.
fn user_object(ty: &Type) -> Option<&TraitObject> {
    match ty {
        Type::TraitObject(object) if matches!(object.trait_id, TraitId::User(_)) => Some(object),
        Type::Std(StdType::Pin | StdType::Box, held) => held.first().and_then(user_object),
        Type::Reference { pointee, .. } => user_object(pointee),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::TraitObject(_)
        | Type::Host(_) => None,
    }
}

/// The runtime's waker, as a value.
fn waker() -> SwiftExpression {
    Runtime::Wakers(Wakers::Waker).value()
}

impl<'ir> Lowering<'ir, '_> {
    /// The call `call` of `function`, with `arguments`, which gives a value of `ty`.
    pub(crate) fn future_call(
        &mut self,
        function: FutureFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(arguments.iter(), out)?;
        let mut values = values.into_iter();
        let mut operand = || {
            let value = values.next();
            if value.is_none() {
                self.module.error(
                    span,
                    "rydshift: a call of a future's function without its operands",
                );
            }
            value
        };
        Some(match function {
            // A future is its own, a pin of a place is the place, which Swift never moves, and
            // the context an async body is resumed with is the poll's.
            FutureFunction::IntoFuture
            | FutureFunction::PinNewUnchecked
            | FutureFunction::PinIntoInner
            | FutureFunction::GetContext => operand()?,
            FutureFunction::Poll => {
                let (future, context) = (operand()?, operand()?);
                // Each poll hands the location an async body that tracks its caller reports.
                let Some(caller) = call.caller else {
                    self.module.error(
                        span,
                        "rydshift: a poll without the location it hands what it polls",
                    );
                    return None;
                };
                let at = Argument {
                    label: Some("at".to_owned()),
                    value: self.caller_location(caller, span)?,
                };
                // A pin or a box of the runtime's future polls the future it holds, which Swift
                // never moves, through `Pin<P>`'s and `Box<F>`'s impls: the location says which.
                if let Some(proof) = call.proofs.first()
                    && runtime_future_output(&proof.trait_ref.self_ty).is_none()
                    && let Some(held) = held_future(&proof.trait_ref.self_ty, future.clone())
                {
                    return Some(
                        held.member("poll")
                            .call_with(vec![Argument::unlabelled(context), at])
                            .tried(),
                    );
                }
                // An object of the crate's trait with `Future` as a supertrait polls the runtime's
                // future it views the value as.
                if let Some(proof) = call.proofs.first()
                    && let ProofSource::Vtable { supertraits, .. } = &proof.source
                    && let Some(object) = user_object(&proof.trait_ref.self_ty)
                {
                    let placed = arguments.first().map_or(future.clone(), |argument| {
                        future_place(&argument.ty, future)
                    });
                    let viewed = self.supertrait_object(placed, object, supertraits, None, span)?;
                    return Some(
                        viewed
                            .member("poll")
                            .call_with(vec![Argument::unlabelled(context), at])
                            .tried(),
                    );
                }
                match call.proofs.first() {
                    // An impl of the crate's, or one a bound hands in, polls its value through its
                    // witness; the runtime's future, which a `dyn Future` is too, polls itself.
                    Some(proof)
                        if !matches!(
                            proof.source,
                            ProofSource::Builtin | ProofSource::Vtable { .. }
                        ) && runtime_future_output(&proof.trait_ref.self_ty).is_none() =>
                    {
                        let placed = arguments.first().map_or(future.clone(), |argument| {
                            future_place(&argument.ty, future)
                        });
                        SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                            .member("pollInPlace")
                            .call_with(vec![
                                Argument::unlabelled(SwiftExpression::InOut(Box::new(placed))),
                                Argument::unlabelled(context),
                                at,
                            ])
                            .tried()
                    }
                    Some(_) | None => {
                        let placed = arguments.first().map_or(future.clone(), |argument| {
                            future_place(&argument.ty, future)
                        });
                        placed
                            .member("poll")
                            .call_with(vec![Argument::unlabelled(context), at])
                            .tried()
                    }
                }
            }
            FutureFunction::WakerNoop => waker().member("noop"),
            FutureFunction::RawWakerNew => Runtime::Wakers(Wakers::RawWaker)
                .value()
                .call(vec![operand()?, operand()?]),
            FutureFunction::RawWakerVTableNew => Runtime::Wakers(Wakers::RawWakerVTable)
                .value()
                .member("promoted")
                .call(vec![operand()?, operand()?, operand()?, operand()?]),
            FutureFunction::RawWakerVTableOfStatic => Runtime::Wakers(Wakers::RawWakerVTable)
                .value()
                .call(vec![operand()?, operand()?, operand()?, operand()?]),
            FutureFunction::WakerFromRaw => waker().call_labelled("raw", operand()?),
            FutureFunction::WakerNew => waker().call(vec![operand()?, operand()?]),
            FutureFunction::WakerFromFunction => waker().call_labelled("function", operand()?),
            FutureFunction::WakerData => operand()?.member("data"),
            FutureFunction::WakerVTable => operand()?.member("vtable"),
            FutureFunction::WakerWillWake => operand()?.member("willWake").call(vec![operand()?]),
            FutureFunction::ContextFromWaker => {
                Runtime::Context.value().call_with(vec![Argument {
                    label: Some("fromWaker".to_owned()),
                    value: operand()?,
                }])
            }
            FutureFunction::ContextWaker => operand()?.member("waker"),
            FutureFunction::ContextLocalWaker => operand()?.member("localWaker"),
            // The driver hands the `()` the context gives where it holds no data, last.
            FutureFunction::ContextExt => {
                let context = operand()?;
                context.member("ext").call_labelled("unit", operand()?)
            }
            FutureFunction::ContextBuilderFromWaker => Runtime::ContextBuilder
                .value()
                .call_labelled("fromWaker", operand()?),
            FutureFunction::ContextBuilderFrom => Runtime::ContextBuilder
                .value()
                .call_labelled("of", operand()?),
            FutureFunction::ContextBuilderWaker => {
                operand()?.member("withWaker").call(vec![operand()?])
            }
            FutureFunction::ContextBuilderLocalWaker => {
                operand()?.member("withLocalWaker").call(vec![operand()?])
            }
            FutureFunction::ContextBuilderExt => {
                operand()?.member("withExt").call(vec![operand()?])
            }
            FutureFunction::ContextBuilderBuild => operand()?.member("build").call(Vec::new()),
            FutureFunction::WakerWake => operand()?.member("wake").call(Vec::new()).tried(),
            FutureFunction::WakerWakeOwned => {
                operand()?.member("wakeOwned").call(Vec::new()).tried()
            }
            // What the closure holds is dropped with the last waker that calls it.
            FutureFunction::WakerFn => {
                let wakeup = operand()?;
                let held = arguments.first().map(|held| &held.ty);
                waker().call_with(self.waker_calling(wakeup, held, span, out)?)
            }
            // A pinned box is the box, which of a function is the function's `Owning`, as
            // `Box::new` makes it.
            FutureFunction::BoxPin => {
                let value = operand()?;
                match arguments.first().map(|argument| &argument.ty) {
                    Some(held) if self.module.callable_signature(held).is_some() => {
                        if self.module.is_owning(held) {
                            value
                        } else {
                            crate::runtime::owning::owning_of(value)
                        }
                    }
                    Some(_) | None => {
                        SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![value])
                    }
                }
            }
            // `as_mut` reborrows the pin a `&mut` reaches; `get_mut` and `get_unchecked_mut` give
            // the `&mut` a `Pin<&mut T>` is.
            FutureFunction::PinAsMut => {
                if let Some(Type::Std(StdType::Pin, pinned)) =
                    arguments.first().map(|pin| pin.ty.peel_references())
                    && let Some(Type::Std(StdType::Box, boxed)) = pinned.first()
                    && let Some(held) = boxed.first()
                {
                    let boxed = operand()?;
                    // A `&mut` of an object is the object; of anything else, its place.
                    if mutable_reference_is_object(held) {
                        boxed.member("value")
                    } else {
                        self.changed_in_box(boxed, held, span, out)?
                    }
                } else {
                    let reborrowed = matches!(
                        arguments.first().map(|pin| &pin.ty),
                        Some(Type::Reference { mutable: true, pointee })
                            if matches!(**pointee, Type::Std(StdType::Pin, _))
                    );
                    if reborrowed {
                        operand()?.member("value")
                    } else {
                        operand()?
                    }
                }
            }
            // A shared pin is the shared reference it pins: what a box, an `Rc` or a `&mut` that
            // is no object of the runtime's holds, and a shared reference itself.
            FutureFunction::PinAsRef => {
                let Some(Type::Std(StdType::Pin, pinned)) =
                    arguments.first().map(|pin| pin.ty.peel_references())
                else {
                    self.module
                        .error(span, "rydshift: a shared pin made of what is no pin");
                    return None;
                };
                if let Some(place) = arguments.first().and_then(|pin| self.placed_pin(pin)) {
                    let pinned = operand()?;
                    match place {
                        PinnedPlace::Kept => pinned,
                        PinnedPlace::Boxed => {
                            let boxed = self.spill(pinned, out);
                            let pointers = || Runtime::RawPointers.value();
                            let lying = pointers()
                                .member("placeAddress")
                                .call_labelled("ofBox", boxed.clone());
                            pointers().member("fixed").call_with(vec![
                                Argument::unlabelled(boxed.member("value")),
                                Argument {
                                    label: Some("at".to_owned()),
                                    value: lying,
                                },
                            ])
                        }
                    }
                } else if pinned.first().is_some_and(pointer_holds) {
                    operand()?.member("value")
                } else {
                    operand()?
                }
            }
            // Yielding the thread to another is nothing to a program of one.
            FutureFunction::ThreadYield => SwiftExpression::Tuple(Vec::new()),
            // A ready future dropped before it is polled drops what it holds.
            FutureFunction::Ready => {
                let value = operand()?;
                let dropping = match arguments.first() {
                    Some(held) => self.glue_drop(&held.ty, span)?,
                    None => None,
                };
                let made = SwiftExpression::TypeName(self.ty(ty, span)?).member("ready");
                match dropping {
                    Some(dropping) => made.call_with(vec![
                        Argument { label: None, value },
                        Argument {
                            label: Some("dropping".to_owned()),
                            value: dropping,
                        },
                    ]),
                    None => made.call(vec![value]),
                }
            }
            FutureFunction::PollIsReady => operand()?.member("isReady"),
            FutureFunction::PollIsPending => operand()?.member("isPending"),
            // What is ready is mapped; what is pending stays so.
            FutureFunction::PollMap => {
                let (poll, mapper) = (operand()?, operand()?);
                poll.member("map").call(vec![mapper]).tried()
            }
            // What a ready `Ok` or `Err` holds is mapped, of a poll of a result or of an option
            // of one, which `map_ok` and `map_err` are each of.
            FutureFunction::PollMapOk | FutureFunction::PollMapErr => {
                let of_option = match arguments.first().map(|poll| &poll.ty) {
                    Some(Type::Std(StdType::Poll, ready)) => {
                        matches!(ready.first(), Some(Type::Std(StdType::Option, _)))
                    }
                    Some(_) | None => {
                        self.module
                            .error(span, "rydshift: `map_ok` or `map_err` of what is no poll");
                        return None;
                    }
                };
                let (of_result, of_some) = if function == FutureFunction::PollMapOk {
                    ("mapOk", "mapSomeOk")
                } else {
                    ("mapErr", "mapSomeErr")
                };
                let method = if of_option { of_some } else { of_result };
                let (poll, mapper) = (operand()?, operand()?);
                poll.member(method).call(vec![mapper]).tried()
            }
        })
    }
}

/// The runtime's future a pin, a box or a `&mut` of type `ty` holds, reached from `value`: a pin
/// is what it pins, a box holds its value, and a `&mut` of what changes in place is the value.
/// None where what it holds is no runtime future.
fn held_future(ty: &Type, value: SwiftExpression) -> Option<SwiftExpression> {
    if runtime_future_output(ty).is_some() {
        return Some(value);
    }
    match ty {
        Type::Std(StdType::Pin, pinned) => held_future(pinned.first()?, value),
        Type::Std(StdType::Box, held) => held_future(held.first()?, value.member("value")),
        Type::Reference {
            mutable: true,
            pointee,
        } if mutable_reference_is_object(pointee) => held_future(pointee, value),
        Type::Reference {
            mutable: true,
            pointee,
        } => held_future(pointee, value.member("value")),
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
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
}

/// The value a pin or mutable reference passed to `Future::poll` names in place.
fn future_place(ty: &Type, value: SwiftExpression) -> SwiftExpression {
    match ty {
        Type::Std(StdType::Pin, arguments) => arguments
            .first()
            .map_or(value.clone(), |pinned| future_place(pinned, value)),
        Type::Reference {
            mutable: true,
            pointee,
        } if mutable_reference_is_object(pointee) => value,
        Type::Reference {
            mutable: true,
            pointee,
        } => future_place(pointee, value.member("value")),
        Type::Std(StdType::Box, arguments) => arguments.first().map_or(value.clone(), |held| {
            future_place(held, value.member("value"))
        }),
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
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => value,
    }
}

/// Whether a pin of `pointer` holds what it reaches behind a field of the runtime's: a box, an
/// `Rc`, or a `&mut` of what is no object of the runtime's.
fn pointer_holds(pointer: &Type) -> bool {
    match pointer {
        Type::Reference {
            mutable: true,
            pointee,
        } => !mutable_reference_is_object(pointee),
        Type::Std(StdType::Box | StdType::Rc, _) => true,
        Type::Reference { mutable: false, .. }
        | Type::RawPointer { .. }
        | Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => false,
    }
}
