//! `cmp::max_by`, `min_by`, `max_by_key` and `min_by_key`: which of two values a comparison or a
//! key chooses, by the runtime's `Cmp`, which drops the value it does not choose where that has
//! glue, and both as a comparison or a key panics.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use super::proved;
use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::drops::drop_each;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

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
        let key_drop = match chooser {
            Chooser::MaxBy | Chooser::MinBy => None,
            Chooser::MaxByKey | Chooser::MinByKey => {
                let Some(proof) = proved(call, StdTrait::PartialOrd) else {
                    self.module.error(
                        span,
                        "rydshift: a choice by a key without the key's `PartialOrd`",
                    );
                    return None;
                };
                Some((
                    SwiftExpression::Metatype(self.module.witness_type(proof, span)?),
                    self.glue_drop(&proof.trait_ref.self_ty, span)?,
                ))
            }
        };
        let dropping = self.glue_drop(&chosen.ty, span)?;
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        if let Some((ordering, key_drop)) = key_drop {
            values.push(ordering);
            if key_drop.is_none() && dropping.is_some() {
                values.push(SwiftExpression::Literal(crate::swift::Literal::Nil));
            } else {
                values.extend(key_drop);
            }
            if dropping.is_none() && values.len() == 5 {
                values.push(SwiftExpression::Literal(crate::swift::Literal::Nil));
            }
        }
        values.extend(dropping);
        if !owned.is_empty() {
            let fixed = match chooser {
                Chooser::MaxBy | Chooser::MinBy => 4,
                Chooser::MaxByKey | Chooser::MinByKey => 6,
            };
            while values.len() < fixed {
                values.push(SwiftExpression::Literal(Literal::Nil));
            }
            let drops = owned
                .into_iter()
                .map(|value| {
                    vec![Statement::Expression(
                        value.member("drop").call(Vec::new()).tried(),
                    )]
                })
                .collect();
            values.push(SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: drop_each(drops),
            });
        }
        let made = Runtime::Cmp
            .value()
            .member(chooser.method())
            .call(values)
            .tried();
        Some(made)
    }
}
