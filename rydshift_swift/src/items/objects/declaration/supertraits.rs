//! The witnesses of a trait object's supertraits of the crate's, in its namespace: each conforms
//! to the supertrait's protocol with the object as its `Value`, which answers the supertrait's
//! methods as it answers its own, so generic code bound by a supertrait is handed the object.

use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::TraitObject;

use super::witness::Conformed;
use super::witness::generics::owner_opened;
use crate::SwiftCodegen;
use crate::items::objects::shape::{Inherited, ObjectShape, inherited_object};
use crate::items::objects::supertrait_witness_name;
use crate::swift::Declaration;

impl<'ir> SwiftCodegen<'ir> {
    /// The witness of each supertrait of the crate's that `owner`'s trait has, directly or
    /// through another, once each.
    pub(super) fn supertrait_witnesses(
        &self,
        owner: &ObjectShape<'ir>,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut seen = vec![owner.symbol];
        let mut pending = Vec::new();
        self.reached_supertraits(owner, &owner_opened(owner), &mut seen, &mut pending, place)?;
        let mut declarations = Vec::new();
        while let Some((shape, object)) = pending.pop() {
            let Some(path) = self.context.index.path(self.context.krate, shape.symbol) else {
                self.error(
                    place,
                    "rydshift: a supertrait the Swift back end cannot name",
                );
                return None;
            };
            let conformed = Conformed {
                shape: &shape,
                object: object.clone(),
                name: supertrait_witness_name(&path),
            };
            declarations.push(self.conformed_witness(owner, &conformed, Some(place))?);
            self.reached_supertraits(&shape, &object, &mut seen, &mut pending, place)?;
        }
        Some(declarations)
    }

    /// Each supertrait of the crate's of `shape`'s trait not yet `seen`, at the types `object`,
    /// its trait's object, fixes.
    fn reached_supertraits(
        &self,
        shape: &ObjectShape<'ir>,
        object: &TraitObject,
        seen: &mut Vec<SymbolId>,
        pending: &mut Vec<(ObjectShape<'ir>, TraitObject)>,
        place: SpanId,
    ) -> Option<()> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        for supertrait in &shape.supertraits {
            let symbol = match supertrait.inherited {
                Inherited::User(symbol) => symbol,
                // The standard library's are the object's own, as its formatting is.
                Inherited::Any
                | Inherited::Iterator
                | Inherited::Error
                | Inherited::Standard(_)
                | Inherited::Held => continue,
            };
            if seen.contains(&symbol) {
                continue;
            }
            seen.push(symbol);
            let inherited_shape = self.object_shape_at(symbol, Some(place))?;
            let inherited_trait = self.context.index.trait_item(symbol)?;
            let inherited = inherited_object(
                shape,
                object,
                &inherited_shape,
                &supertrait.trait_ref,
                &trait_item.generics.projections,
                &inherited_trait.generics.projections,
            );
            pending.push((inherited_shape, inherited));
        }
        Some(())
    }
}
