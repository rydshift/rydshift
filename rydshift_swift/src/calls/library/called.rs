//! How a call of the standard library becomes a call of the runtime's: a static of one of its
//! types, or a method of the first argument, tried where it may panic.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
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
    pub(in crate::calls) fn runtime_call(
        &mut self,
        called: Called,
        panics: Panics,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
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

/// The proof of `bound` among those `call` is handed.
pub(super) fn proved(call: &Call, bound: StdTrait) -> Option<&Proof> {
    call.proofs
        .iter()
        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(bound))
}
