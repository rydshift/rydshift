//! What threads wait on and hand each other values through: the runtime's `Condvar`, `Barrier`
//! and the channels of `mpsc` (`sync/Condvar.swift`, `sync/Barrier.swift`, `sync/mpsc/`), each
//! made by its static and asked by its methods.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::sync::SyncFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::iterators::owning::Called as ClosureCall;
use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::{Concurrency, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::changed_in_place;

/// The two forms of a wait of the runtime's `Condvar` that asks a condition of what the guard
/// guards: handed a `MutRef` of it, or the object of the runtime's that a `&mut` of it is.
struct Judged {
    by_place: &'static str,
    by_object: &'static str,
}

const WAIT_WHILE: Judged = Judged {
    by_place: "waitWhile",
    by_object: "waitWhileObject",
};

const WAIT_TIMEOUT_WHILE: Judged = Judged {
    by_place: "waitTimeoutWhile",
    by_object: "waitTimeoutWhileObject",
};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn sync_call(
        &mut self,
        function: SyncFunction,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (called, panics) = match function {
            SyncFunction::CondvarNew => {
                return Some(
                    Runtime::Concurrency(Concurrency::Condvar)
                        .value()
                        .call(Vec::new()),
                );
            }
            // A wait panics where Rust's does: with a mutex other than the one it first waited with.
            SyncFunction::CondvarWait => (Called::Method("wait"), Panics::May),
            SyncFunction::CondvarWaitWhile => {
                (Called::Method(judged(&WAIT_WHILE, arguments)), Panics::May)
            }
            SyncFunction::CondvarWaitTimeout => (Called::Method("waitTimeout"), Panics::May),
            SyncFunction::CondvarWaitTimeoutMs => (Called::Method("waitTimeoutMs"), Panics::May),
            SyncFunction::CondvarWaitTimeoutWhile => (
                Called::Method(judged(&WAIT_TIMEOUT_WHILE, arguments)),
                Panics::May,
            ),
            SyncFunction::CondvarNotifyOne => (Called::Method("notifyOne"), Panics::Never),
            SyncFunction::CondvarNotifyAll => (Called::Method("notifyAll"), Panics::Never),
            SyncFunction::WaitTimeoutResultTimedOut => (Called::Method("timedOut"), Panics::Never),
            SyncFunction::BarrierNew => {
                let values = self.operands(arguments.iter(), out)?;
                return Some(
                    Runtime::Concurrency(Concurrency::Barrier)
                        .value()
                        .call(values),
                );
            }
            SyncFunction::BarrierWait => (Called::Method("wait"), Panics::Never),
            SyncFunction::BarrierWaitResultIsLeader => (Called::Method("isLeader"), Panics::Never),
            SyncFunction::Channel => {
                return self.made_channel("channel", arguments, output, span, out);
            }
            SyncFunction::SyncChannel => {
                return self.made_channel("syncChannel", arguments, output, span, out);
            }
            SyncFunction::SenderSend | SyncFunction::SyncSenderSend => {
                (Called::Method("send"), Panics::Never)
            }
            SyncFunction::SyncSenderTrySend => (Called::Method("trySend"), Panics::Never),
            SyncFunction::ReceiverRecv => (Called::Method("recv"), Panics::Never),
            SyncFunction::ReceiverTryRecv => (Called::Method("tryRecv"), Panics::Never),
            // Reading the clock may panic, as Rust's `Instant::now` does.
            SyncFunction::ReceiverRecvTimeout => (Called::Method("recvTimeout"), Panics::May),
            SyncFunction::ReceiverIter => return self.received_items("iter", arguments, span, out),
            SyncFunction::ReceiverTryIter => {
                return self.received_items("tryIter", arguments, span, out);
            }
        };
        if matches!(
            function,
            SyncFunction::CondvarWaitWhile | SyncFunction::CondvarWaitTimeoutWhile
        ) {
            self.library_runtime_call(
                (called, panics),
                ClosureCall::ByReference,
                arguments,
                output,
                span,
                out,
            )
        } else {
            self.runtime_call(called, panics, arguments, span, out)
        }
    }

    /// `mpsc::channel` or `mpsc::sync_channel`: the runtime's `Receiver<T>.channel` or
    /// `syncChannel`, handed the drop of a message where messages have glue, which the receiver's
    /// drop runs on those the channel still holds, oldest first.
    fn made_channel(
        &mut self,
        made_by: &'static str,
        arguments: &'ir [Expression],
        output: &'ir Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // What it gives is its sender and its receiver, whose argument is the type of a message.
        let message = if let Type::Tuple(parts) = output
            && let Some(Type::Std(StdType::Receiver, messages)) = parts.get(1)
        {
            messages.first()
        } else {
            None
        };
        let Some(message) = message else {
            self.module
                .error(span, "rydshift: a channel without the type of its messages");
            return None;
        };
        // A type parameter whose values may have glue is dropped by what the function is handed,
        // and one it is handed nothing for is held by its callers to types without any.
        let message_drop = self.glue_drop(message, span)?;
        let mut values = self.operands(arguments.iter(), out)?;
        values.extend(message_drop);
        let receiver =
            Runtime::Concurrency(Concurrency::Receiver).ty(vec![self.ty(message, span)?]);
        Some(
            SwiftExpression::TypeName(receiver)
                .member(made_by)
                .call(values),
        )
    }

    /// A receiver's iterator, of `recv` or of `try_recv`, which drops what the standard library
    /// drops of the messages it gives.
    fn received_items(
        &mut self,
        made_by: &'static str,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let message = match arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            Some(Type::Std(StdType::Receiver, parts)) => parts.first(),
            Some(_) | None => None,
        };
        let Some(message) = message else {
            self.module.error(
                span,
                "rydshift: a receiver's iterator without the type of its messages",
            );
            return None;
        };
        let receiver = self.one(arguments, span, out)?;
        self.module
            .items_dropped(receiver.member(made_by).call(Vec::new()), message, span)
    }
}

/// The form of `forms` a call of a wait whose guard is its second argument takes.
fn judged(forms: &Judged, arguments: &[Expression]) -> &'static str {
    let object = arguments.get(1).is_some_and(|held| {
        matches!(&held.ty, Type::Std(StdType::MutexGuard, parts)
            if parts.first().is_some_and(changed_in_place))
    });
    if object {
        forms.by_object
    } else {
        forms.by_place
    }
}
