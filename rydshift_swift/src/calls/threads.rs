//! `std::thread`: threads of the runtime's, started over pthread, their handles, scopes and
//! builders, and each thread's own values. A thread's closure, and a scope's, is the function
//! or the `Owning` it is, which the runtime drops once it returns where it owns a value with glue;
//! what a thread gives is dropped by the runtime where nothing joins it, handed its glue.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::thread::ThreadFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::cells::held;
use super::proof_of;
use crate::body::Lowering;
use crate::decisions;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};
use crate::types::changed_in_place;

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn thread_call(
        &mut self,
        function: ThreadFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let starts = matches!(
            function,
            ThreadFunction::Spawn
                | ThreadFunction::Scope
                | ThreadFunction::ScopeSpawn
                | ThreadFunction::BuilderSpawn
                | ThreadFunction::BuilderSpawnScoped
        );
        // Every value of a program of the main actor is the main thread's.
        if starts && self.module.context.program.isolation == decisions::Isolation::MainActor {
            return self.module.unsupported(
                Some(span),
                "a thread started by a program whose code is the main actor's",
            );
        }
        let threads = || Runtime::Threads.value();
        let values = self.operands(arguments.iter(), out)?;
        let mut rest = values.clone().into_iter();
        let first = rest.next();
        let rest: Vec<SwiftExpression> = rest.collect();
        let receiver = |lowering: &Self| -> Option<SwiftExpression> {
            if first.is_none() {
                lowering.module.error(
                    span,
                    "rydshift: a method of `std::thread` without its receiver",
                );
            }
            first.clone()
        };
        let method = |lowering: &Self, name: &str, handed: Vec<SwiftExpression>| {
            Some(receiver(lowering)?.member(name).call(handed))
        };
        Some(match function {
            ThreadFunction::AvailableParallelism => {
                return self
                    .module
                    .unsupported(Some(span), "`thread::available_parallelism`");
            }
            ThreadFunction::ThreadIdAsU64 => {
                return self.module.unsupported(Some(span), "`ThreadId::as_u64`");
            }
            ThreadFunction::LocalKeyTryWith => {
                return self.module.unsupported(Some(span), "`LocalKey::try_with`");
            }
            ThreadFunction::BuilderNew => {
                SwiftExpression::TypeName(Runtime::ThreadBuilder.ty(Vec::new())).call(Vec::new())
            }
            ThreadFunction::Current => threads().member("current").call(Vec::new()),
            ThreadFunction::Park => threads().member("park").call(Vec::new()),
            ThreadFunction::Sleep => threads().member("sleep").call(values),
            ThreadFunction::SleepMs => threads().member("sleepMs").call(values),
            ThreadFunction::ParkTimeout => threads().member("parkTimeout").call(values),
            ThreadFunction::Spawn => {
                self.started(threads(), "spawn", values, held(output), span)?
            }
            ThreadFunction::Scope => {
                self.started(threads(), "scope", values, Some(output), span)?
            }
            ThreadFunction::ScopeSpawn => {
                self.started(receiver(self)?, "spawn", rest, held(output), span)?
            }
            ThreadFunction::BuilderSpawn => {
                let given = spawned_handle(output).and_then(held);
                self.started(receiver(self)?, "spawn", rest, given, span)?
            }
            ThreadFunction::BuilderSpawnScoped => {
                let given = spawned_handle(output).and_then(held);
                self.started(receiver(self)?, "spawnScoped", rest, given, span)?
            }
            ThreadFunction::ScopedJoinHandleJoin | ThreadFunction::JoinHandleJoin => {
                method(self, "join", rest)?
            }
            ThreadFunction::ScopedJoinHandleIsFinished | ThreadFunction::JoinHandleIsFinished => {
                method(self, "isFinished", rest)?
            }
            ThreadFunction::ScopedJoinHandleThread | ThreadFunction::JoinHandleThread => {
                receiver(self)?.member("thread")
            }
            ThreadFunction::BuilderName => method(self, "name", rest)?,
            ThreadFunction::BuilderStackSize => method(self, "stackSize", rest)?,
            ThreadFunction::ThreadName => receiver(self)?.member("name"),
            ThreadFunction::ThreadId => receiver(self)?.member("id"),
            ThreadFunction::ThreadUnpark => method(self, "unpark", rest)?,
            ThreadFunction::LocalKeyWith => method(self, "with", rest)?.tried(),
            ThreadFunction::LocalKeySet => method(self, "set", rest)?.tried(),
            ThreadFunction::LocalKeyReplace => method(self, "replace", rest)?.tried(),
            ThreadFunction::LocalKeyGet => method(self, "get", rest)?.tried(),
            ThreadFunction::LocalKeyUpdate => method(self, "update", rest)?.tried(),
            ThreadFunction::LocalKeyTake => {
                let Some(proof) = proof_of(&call.proofs, StdTrait::Default) else {
                    self.module.error(
                        span,
                        "rydshift: a `take` of a thread's own cell without the `Default` it makes",
                    );
                    return None;
                };
                let making = SwiftExpression::Metatype(self.module.witness_type(proof, span)?);
                method(self, "take", vec![making])?.tried()
            }
            ThreadFunction::LocalKeyWithBorrow => method(self, "withBorrow", rest)?.tried(),
            // The closure is lent the place of the value, or the value where it is an object.
            ThreadFunction::LocalKeyWithBorrowMut => {
                let cell = arguments.first().and_then(|key| held(&key.ty));
                let name = if cell.and_then(held).is_some_and(changed_in_place) {
                    "withBorrowMutObject"
                } else {
                    "withBorrowMut"
                };
                method(self, name, rest)?.tried()
            }
        })
    }

    /// `receiver`'s `name` of `handed`, which starts a thread or runs a scope, handed the glue of
    /// `given`, what its closure gives, where it has any: the runtime drops it where nothing
    /// else takes it.
    fn started(
        &self,
        receiver: SwiftExpression,
        name: &str,
        handed: Vec<SwiftExpression>,
        given: Option<&Type>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut arguments: Vec<Argument> = handed.into_iter().map(Argument::unlabelled).collect();
        arguments.push(self.given_drop(given, span)?);
        Some(receiver.member(name).call_with(arguments).tried())
    }

    /// The `drop:` argument of what starts a thread or runs a scope: the glue of `given`, what its
    /// closure gives, where it has any, which the runtime runs where nothing else takes it.
    fn given_drop(&self, given: Option<&Type>, span: SpanId) -> Option<Argument> {
        let value = match given {
            Some(ty) if self.module.has_glue(ty, span)? => {
                self.module.dropping_closure(ty, span)?
            }
            Some(_) | None => SwiftExpression::Literal(Literal::Nil),
        };
        Some(Argument {
            label: Some("drop".to_owned()),
            value,
        })
    }
}

/// The handle in what a builder's spawn gives: `io::Result<JoinHandle<T>>`.
fn spawned_handle(output: &Type) -> Option<&Type> {
    if let Type::Std(StdType::Result, parts) = output {
        parts.first()
    } else {
        None
    }
}
