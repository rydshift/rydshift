//! `Vec::splice`, whose replacements are made an iterator once its range is checked and put in
//! place by the drop of the `Splice` it gives.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::ranges::slice_bounds;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// What a splice is handed: the vector, its range and its replacements as they are handed, and
/// the drop of an element, where the elements have glue.
pub(super) struct Splicing {
    pub(super) vector: SwiftExpression,
    pub(super) handed: Vec<SwiftExpression>,
    pub(super) element_drop: Option<SwiftExpression>,
}

impl<'ir> Lowering<'ir, '_> {
    /// The `Splice` of `splicing`, a call of `splice` on `arguments`.
    pub(super) fn spliced(
        &mut self,
        splicing: Splicing,
        arguments: &'ir [Expression],
        call: &'ir Call,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let missing = "rydshift: a splice without its range and replacements";
        let (Some(range), Some(replacements)) = (arguments.get(1), arguments.get(2)) else {
            self.module.error(span, missing);
            return None;
        };
        if !slice_bounds(&range.ty) {
            self.module.error(
                span,
                "rydshift: a resolved vector splice range was not normalized to slice bounds",
            );
            return None;
        }
        let Some(Type::Std(StdType::Vec, elements)) =
            arguments.first().map(|vector| vector.ty.peel_references())
        else {
            self.module
                .error(span, "rydshift: a splice of other than a vector");
            return None;
        };
        let Some(element) = elements.first() else {
            self.module
                .error(span, "rydshift: a splice of other than a vector");
            return None;
        };
        let mut handed = splicing.handed.into_iter();
        let (Some(bounds), Some(replacing)) = (handed.next(), handed.next()) else {
            self.module.error(span, missing);
            return None;
        };
        let held = self.spill(replacing, out);
        let iterator = self.iterator_of(held.clone(), &replacements.ty, &call.proofs, span)?;
        let made = SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: Runtime::Iter.ty(vec![self.ty(element, span)?]),
            body: vec![Statement::Return(Some(iterator))],
        };
        let mut handed = vec![
            Argument {
                label: None,
                value: bounds,
            },
            Argument {
                label: None,
                value: made,
            },
        ];
        let unmade = self.module.drop_value(&replacements.ty, held, span)?;
        if !unmade.is_empty() {
            handed.push(Argument {
                label: Some("unmade".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: unmade,
                },
            });
        }
        let spliced = splicing.vector.member("splice").call_with(handed).tried();
        Some(match splicing.element_drop {
            Some(dropping) => spliced.member("dropping").call(vec![dropping]),
            None => spliced,
        })
    }
}
