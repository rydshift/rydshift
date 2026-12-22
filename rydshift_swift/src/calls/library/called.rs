//! How a call of the standard library becomes a call of the runtime's: a static of one of its
//! types, or a method of the first argument, tried where it may panic.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::calls::iterators::owning::Called as ClosureCall;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

/// How a function of the runtime is called: a static of one of its types, or a method of what it
/// is called on, its first argument.
#[derive(Clone, Copy)]
pub(in crate::calls) enum Called {
    Made(Runtime, &'static str),
    Method(&'static str),
}

/// Whether a function of the runtime may panic, and is called with `try`.
#[derive(Clone, Copy)]
pub(in crate::calls) enum Panics {
    May,
    Never,
}

impl<'ir> Lowering<'ir, '_> {
    /// A general library call, including the lifetime of closures that own values with glue,
    /// which the library calls as `closures` says.
    pub(in crate::calls) fn library_runtime_call(
        &mut self,
        (called, panics): (Called, Panics),
        closures: ClosureCall,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let called = match called {
            Called::Made(Runtime::Ref, "map") => Called::Made(
                Runtime::Ref,
                self.mapped_guard(arguments.first().map(|guard| &guard.ty), output),
            ),
            Called::Made(..) | Called::Method(_) => called,
        };
        let mut values = self.operands(arguments.iter(), out)?;
        if let (Some(value), Some(receiver)) = (values.first_mut(), arguments.first()) {
            *value = self.laid_out_lock(value.clone(), &receiver.ty, span);
        }
        let owned = self.owned_closures(&mut values, arguments, None, closures, span, out)?;
        let made = self.runtime_call_values(called, panics, values, span)?;
        if owned.is_empty() {
            return Some(made);
        }
        self.dropping_after_made(made, owned, output, span)
    }

    pub(in crate::calls) fn runtime_call(
        &mut self,
        called: Called,
        panics: Panics,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let values = self.operands(arguments.iter(), out)?;
        self.runtime_call_values(called, panics, values, span)
    }

    /// A call of the runtime handed already-lowered `values`.
    pub(in crate::calls) fn runtime_call_values(
        &self,
        called: Called,
        panics: Panics,
        values: Vec<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut values = values.into_iter();
        let call = match called {
            Called::Made(runtime, name) => runtime.value().member(name).call(values.collect()),
            Called::Method(name) => {
                let Some(receiver) = values.next() else {
                    self.module.error(
                        span,
                        "rydshift: a method of the runtime's without its receiver",
                    );
                    return None;
                };
                receiver.member(name).call(values.collect())
            }
        };
        Some(match panics {
            Panics::May => call.tried(),
            Panics::Never => call,
        })
    }
}

/// How `function` calls a closure it is handed: once at most, by value, for those that take an
/// `FnOnce`, whose captures drop as that call ends; by reference otherwise.
pub(in crate::calls) fn closure_call(function: LibraryFunction) -> ClosureCall {
    if matches!(
        function,
        LibraryFunction::OptionInspect
            | LibraryFunction::ResultMapOrElse
            | LibraryFunction::ResultInspect
            | LibraryFunction::ResultInspectErr
            | LibraryFunction::ResultUnwrapOrElse
            | LibraryFunction::RefMap
    ) {
        ClosureCall::ByValue
    } else {
        ClosureCall::ByReference
    }
}

/// The proof of `bound` among those `call` is handed.
pub(super) fn proved(call: &Call, bound: StdTrait) -> Option<&Proof> {
    call.proofs
        .iter()
        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(bound))
}
