//! What async code calls of the standard library: a future as itself, polled by the runtime's or
//! by the crate's impl, a pin of what Swift never moves, and the context and the waker a poll
//! hands on.

use rydshift_ir::call::{Call, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::runtime_future_output;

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
            | FutureFunction::GetContext => operand()?,
            FutureFunction::Poll => {
                let (future, context) = (operand()?, operand()?);
                match call.proofs.first() {
                    // An impl of the crate's, or one a bound hands in, polls its value through its
                    // witness; the runtime's future, which a `dyn Future` is too, polls itself.
                    Some(proof)
                        if !matches!(
                            proof.source,
                            ProofSource::Builtin | ProofSource::Vtable { .. }
                        ) && runtime_future_output(&proof.trait_ref.self_ty).is_none() =>
                    {
                        SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                            .member("poll")
                            .call(vec![future, context])
                            .tried()
                    }
                    Some(_) | None => future.member("poll").call(vec![context]).tried(),
                }
            }
            FutureFunction::WakerNoop => Runtime::Waker.value().member("noop"),
            FutureFunction::ContextFromWaker => {
                Runtime::Context.value().call_with(vec![Argument {
                    label: Some("fromWaker".to_owned()),
                    value: operand()?,
                }])
            }
            FutureFunction::ContextWaker => operand()?.member("waker"),
            FutureFunction::WakerWake => operand()?.member("wake").call(Vec::new()),
            // A pinned box is the box.
            FutureFunction::BoxPin => {
                SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![operand()?])
            }
            // `as_mut` reborrows the pin a `&mut` reaches; `get_mut` and `get_unchecked_mut` give
            // the `&mut` a `Pin<&mut T>` is.
            FutureFunction::PinAsMut => {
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
