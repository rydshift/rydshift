//! The formatting witness a conformer reaches through its supertraits.

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::super::shape::Formatted;
use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    pub(super) fn format_witness_type(
        &self,
        symbol: SymbolId,
        formatted: Formatted,
        witness: &SwiftType,
        place: SpanId,
    ) -> Option<SwiftType> {
        let trait_item = self.context.index.trait_item(symbol)?;
        let position = trait_item
            .generics
            .bounds
            .iter()
            .position(|supertrait| supertrait.trait_id == formatted.trait_id());
        if let Some(position) = position {
            return Some(witness.clone().member(
                &crate::witnesses::associated::bound_member(position),
                Vec::new(),
            ));
        }
        for supertrait in &trait_item.supertraits {
            let TraitId::User(inherited) = supertrait.trait_id else {
                continue;
            };
            if !self
                .object_shape(inherited)
                .ok()
                .is_some_and(|shape| shape.formats.contains(&formatted))
            {
                continue;
            }
            let Some(position) = trait_item
                .generics
                .bounds
                .iter()
                .position(|bound| bound == supertrait)
            else {
                self.error(place, "rydshift: a supertrait its trait is not bound by");
                return None;
            };
            let inherited_witness = witness.clone().member(
                &crate::witnesses::associated::bound_member(position),
                Vec::new(),
            );
            return self.format_witness_type(inherited, formatted, &inherited_witness, place);
        }
        self.error(place, "rydshift: a supertrait its trait is not bound by");
        None
    }
}
