//! Identifying the ordered collection the dispatcher sent here.

use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::symbol::SpanId;

use super::Ordered;
use crate::body::Lowering;

impl Ordered {
    pub(super) fn of(
        kind: CollectionKind,
        lowering: &Lowering<'_, '_>,
        span: SpanId,
    ) -> Option<Self> {
        match kind {
            CollectionKind::BTreeMap => Some(Self::Map),
            CollectionKind::BTreeSet => Some(Self::Set),
            CollectionKind::BinaryHeap => Some(Self::Heap),
            CollectionKind::HashMap
            | CollectionKind::HashSet
            | CollectionKind::VecDeque
            | CollectionKind::LinkedList => {
                lowering.module.error(
                    span,
                    "rydshift: an ordered collection's call of another collection",
                );
                None
            }
        }
    }
}
