//! A map's keys or values by value, `into_keys` and `into_values`: the map given up as the
//! iterator of its entries, each giving one half and dropping the other as it is taken.

use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::collections::collection_parts;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal};

/// Which half of each entry a map by value gives.
#[derive(Clone, Copy)]
pub(super) enum Half {
    Keys,
    Values,
}

impl Half {
    /// The keys where `keys` holds, and the values otherwise.
    pub(super) const fn of(keys: bool) -> Self {
        if keys { Self::Keys } else { Self::Values }
    }
}

impl Lowering<'_, '_> {
    /// The half `half` of the entries of `map`, a map of `kind` of type `ty`, by value.
    pub(super) fn map_half(
        &self,
        map: SwiftExpression,
        ty: &Type,
        kind: CollectionKind,
        half: Half,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let parts = collection_parts(ty);
        let (Some(key), Some(value)) = (parts.first(), parts.get(1)) else {
            self.module.error(
                span,
                "rydshift: a map by value without the types of its keys and values",
            );
            return None;
        };
        let (made, label, kept, other) = match half {
            Half::Keys => ("keys", "droppingValue", key, value),
            Half::Values => ("values", "droppingKey", value, key),
        };
        let entries = self.given_up(map, ty, kind, span)?;
        let other_drop = self
            .glue_drop(other, span)?
            .unwrap_or(SwiftExpression::Literal(Literal::Nil));
        let halves = Runtime::MapHalves.value().member(made).call_with(vec![
            Argument::unlabelled(entries),
            Argument {
                label: Some(label.to_owned()),
                value: other_drop,
            },
        ]);
        self.module.items_dropped(halves, kept, span)
    }
}
