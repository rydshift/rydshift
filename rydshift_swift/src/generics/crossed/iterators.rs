//! An iterator of the standard library's crossing a call: one of the same class of the runtime's,
//! made of what it holds crossed, its state kept, and what it adapts crossed as a view whose items
//! cross as they are given (`iter/CrossedItems.swift`, `iter/CrossedAdapters.swift`). Each class is
//! handed a crossing each way of each type it is generic at, the way back for what it drops and
//! for what its closures were written for. One lent mutably is a crossing of it, whose state it
//! takes back as the call ends (`iter/CrossedLent.swift`).

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Instantiation, Toward};
use crate::body::Lowering;
use crate::calls::passed::Deferred;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::iterators::IteratorClass;

impl Lowering<'_, '_> {
    /// `value`, of `declared`, as the side `toward` holds it, where `declared` is an iterator of
    /// the standard library's the runtime holds as a class generic at what it yields: nothing
    /// where it is none.
    pub(super) fn crossed_iterator(
        &mut self,
        value: &SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let class = self.module.iterator_class(declared)?;
        Some(
            self.iterator_crossings(&class, instantiation, toward, span)
                .map(|crossings| crossing_of(value.clone(), &class, crossings)),
        )
    }

    /// `value`, an iterator of `iterated` lent mutably to the callee, as the crossing of it the
    /// callee steps, which it takes the state of back where the call ends: nothing where
    /// `iterated` is no iterator.
    pub(super) fn lent_crossed_iterator(
        &mut self,
        value: &SwiftExpression,
        iterated: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        deferred: &mut Vec<Deferred>,
    ) -> Option<Option<SwiftExpression>> {
        let class = self.module.iterator_class(iterated)?;
        let Some(crossings) = self.iterator_crossings(&class, instantiation, Toward::Callee, span)
        else {
            return Some(None);
        };
        let original = self.fresh("original");
        let lent = self.fresh("lent");
        let made = vec![
            Statement::Let {
                name: original.clone(),
                ty: None,
                value: Some(value.clone()),
            },
            Statement::Let {
                name: lent.clone(),
                ty: None,
                value: Some(crossing_of(
                    SwiftExpression::name(&original),
                    &class,
                    crossings.clone(),
                )),
            },
        ];
        let mut handed = vec![SwiftExpression::name(&lent)];
        handed.extend(crossings);
        let written = vec![Statement::Expression(
            SwiftExpression::name(&original)
                .member("takeBack")
                .call(handed),
        )];
        deferred.push(Deferred { made, written });
        Some(Some(SwiftExpression::name(&lent)))
    }

    /// The crossing each way toward `toward` of each type `class` is generic at, in its order.
    fn iterator_crossings(
        &mut self,
        class: &IteratorClass,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let mut crossings = Vec::new();
        for part in &class.parts {
            for side in [toward, toward.back()] {
                crossings.push(self.placed_crossing(part, instantiation, side, span)?);
            }
        }
        Some(crossings)
    }
}

/// `value`, an iterator of `class`, crossed by `crossings`: an iterator the runtime holds as its
/// `Iter` as a view of itself, and one of a class of its own as one of that class.
fn crossing_of(
    value: SwiftExpression,
    class: &IteratorClass,
    crossings: Vec<SwiftExpression>,
) -> SwiftExpression {
    let method = if class.runtime == Runtime::Iter {
        "crossedItems"
    } else {
        "crossed"
    };
    value.member(method).call(crossings)
}
