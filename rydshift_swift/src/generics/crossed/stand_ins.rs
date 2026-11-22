//! A value of a type parameter the callee holds as another type of its own (`StandIn`): an
//! iterator crosses as the runtime's view of it, which steps the caller's iterator itself and
//! crosses each item as it is given, so whatever the callee steps of it, by value, in place or
//! through a view of a place, the caller's iterator is stepped, and one given back is the caller's
//! iterator again (`iter/CrossedItems.swift`); the `Self` of an impl whose witness is instantiated
//! at such a view crosses as that impl holds it.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Held, Instantiation, StandIn, Toward};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl Lowering<'_, '_> {
    /// `value`, of `declared`, as the side `toward` holds it, where `declared` is a parameter the
    /// callee holds as another type: nothing where it is none.
    pub(super) fn crossed_stand_in(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Some(StandIn { held, .. }) = instantiation.stand_in(declared) else {
            return Some(None);
        };
        Some(Some(match (held, toward) {
            (Held::Iterator { item, .. }, Toward::Callee) => {
                let there = self.placed_crossing(item, instantiation, Toward::Callee, span)?;
                let back = self.placed_crossing(item, instantiation, Toward::Caller, span)?;
                value.member("crossedItems").call(vec![there, back])
            }
            (Held::Iterator { .. }, Toward::Caller) => {
                let caller = self.ty(&instantiation.instantiated(declared), span)?;
                value
                    .member("uncrossed")
                    .call(vec![SwiftExpression::Metatype(caller)])
            }
            (Held::Impl { declared, within }, _) => {
                self.crossed(value, declared, within, toward, span, out)?
            }
        }))
    }
}
