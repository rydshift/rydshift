//! `cmp::max_by`, `min_by`, `max_by_key` and `min_by_key`: which of two values a comparison or a
//! key chooses, by the runtime's `Cmp`, which drops the value it does not choose where that has
//! glue, and both as a comparison or a key panics.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use super::proved;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

/// Which of the four a call is.
#[derive(Clone, Copy)]
pub(super) enum Chooser {
    MaxBy,
    MinBy,
    MaxByKey,
    MinByKey,
}

impl Chooser {
    /// The runtime's name of it.
    fn method(self) -> &'static str {
        match self {
            Chooser::MaxBy => "maxBy",
            Chooser::MinBy => "minBy",
            Chooser::MaxByKey => "maxByKey",
            Chooser::MinByKey => "minByKey",
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `chooser` of `arguments`: the two values and what compares them, then the `PartialOrd`
    /// its `<` of two keys is, and the drop of the values where they have glue.
    pub(super) fn chosen_by(
        &mut self,
        chooser: Chooser,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(chosen) = arguments.first() else {
            self.module
                .error(span, "rydshift: a choice of two values without the values");
            return None;
        };
        let ordering = match chooser {
            Chooser::MaxBy | Chooser::MinBy => None,
            Chooser::MaxByKey | Chooser::MinByKey => {
                let Some(proof) = proved(call, StdTrait::PartialOrd) else {
                    self.module.error(
                        span,
                        "rydshift: a choice by a key without the key's `PartialOrd`",
                    );
                    return None;
                };
                // The keys are temporaries of the comparison, which the runtime does not drop.
                if self.module.has_glue(&proof.trait_ref.self_ty, span)? {
                    return self
                        .module
                        .unsupported(Some(span), "a choice by a key that has a destructor");
                }
                Some(SwiftExpression::Metatype(
                    self.module.witness_type(proof, span)?,
                ))
            }
        };
        let dropping = self.glue_drop(&chosen.ty, span)?;
        let mut values = self.operands(arguments.iter(), out)?;
        values.extend(ordering);
        values.extend(dropping);
        Some(
            Runtime::Cmp
                .value()
                .member(chooser.method())
                .call(values)
                .tried(),
        )
    }
}
