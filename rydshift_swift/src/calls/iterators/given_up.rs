//! A collection of `std::collections` with a destructor given up by its iterator, which drops what
//! it holds where Rust's does: a deque's and a heap's elements as `vec::IntoIter` drops them, a
//! tree's by its own drops, and a hash table's entries as hashbrown's `RawIntoIter` drops them,
//! once its state is dropped as the iterator is made.

use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use crate::body::Lowering;
use crate::calls::collections::collection_parts;
use crate::swift::Expression as SwiftExpression;

impl Lowering<'_, '_> {
    /// The iterator `value`, a collection of `kind` of type `collection`, gives itself up as.
    pub(in crate::calls) fn given_up(
        &self,
        value: SwiftExpression,
        collection: &Type,
        kind: CollectionKind,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let parts = collection_parts(collection);
        let given_up = value.member("intoIter");
        let (item, state) = match kind {
            CollectionKind::BTreeMap | CollectionKind::BTreeSet => {
                return Some(given_up.call(Vec::new()));
            }
            CollectionKind::VecDeque | CollectionKind::BinaryHeap | CollectionKind::LinkedList => {
                (parts.first().cloned(), None)
            }
            CollectionKind::HashSet => (parts.first().cloned(), parts.get(1)),
            CollectionKind::HashMap => (
                parts
                    .get(..2)
                    .map(|entry| Type::Tuple(Tys::new(entry.to_vec()))),
                parts.get(2),
            ),
        };
        let Some(item) = item else {
            self.module.error(
                span,
                "rydshift: a collection given up without the type of what it holds",
            );
            return None;
        };
        let state_drop = match state {
            Some(state) => self.glue_drop(state, span)?,
            None => None,
        };
        let made = match state_drop {
            Some(state_drop) => given_up.call_labelled("droppingState", state_drop).tried(),
            None => given_up.call(Vec::new()),
        };
        self.module.items_dropped(made, &item, span)
    }
}
