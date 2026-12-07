//! What a witness names of its trait's protocol beside its methods, and the scope an impl's
//! names are written in.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType};

use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::callables::{ErasedOf, erased};
use crate::layouts::LayoutScope;
use crate::swift::Declaration;

impl<'ir> SwiftCodegen<'ir> {
    /// What the witness of `implementation`, an impl of `trait_id`, names of its trait's protocol
    /// beside its methods: its `Value`, and the types a protocol of the standard library's leaves
    /// to each impl, with the drop of what an operator gives.
    pub(super) fn named_types(
        &self,
        implementation: &'ir Impl,
        trait_id: TraitId,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let span = Some(place);
        let mut members = Vec::new();
        members.push(Declaration::TypeAlias {
            name: "Value".to_owned(),
            ty: self.swift_type(&implementation.self_ty, span)?,
        });
        if let TraitId::Std(StdTrait::PartialEq | StdTrait::PartialOrd) = trait_id {
            let other = implementation
                .trait_ref
                .as_ref()
                .and_then(|trait_ref| trait_ref.types().next())
                .unwrap_or(&implementation.self_ty);
            members.push(Declaration::TypeAlias {
                name: "Other".to_owned(),
                ty: self.swift_type(other, span)?,
            });
        }
        // An iterator's witness names the type of its items.
        if trait_id == TraitId::Std(StdTrait::Iterator) {
            let Some(item) = implementation
                .associated_types
                .iter()
                .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))
            else {
                self.error(place, "rydshift: an impl of `Iterator` without its `Item`");
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: "Item".to_owned(),
                ty: self.swift_type(&item.ty, span)?,
            });
            // Rust's defaults drop each item they pass over, and the iterator they take.
            members.push(self.associated_drop_function("Item", &item.ty, place)?);
            members.push(self.associated_drop_function(VALUE, &implementation.self_ty, place)?);
        }
        // A future's witness names what it gives.
        if trait_id == TraitId::Std(StdTrait::Future) {
            let Some(output) = implementation.associated_types.iter().find(|associated| {
                associated.id == AssociatedTypeId::Std(StdAssociatedType::Output)
            }) else {
                self.error(place, "rydshift: an impl of `Future` without its `Output`");
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: "Output".to_owned(),
                ty: self.swift_type(&output.ty, span)?,
            });
        }
        // An operator's witness names what it takes on its right and what it gives.
        if let TraitId::Std(StdTrait::Binary(_) | StdTrait::Assign(_)) = trait_id {
            let rhs = implementation
                .trait_ref
                .as_ref()
                .and_then(|trait_ref| trait_ref.types().next())
                .unwrap_or(&implementation.self_ty);
            members.push(Declaration::TypeAlias {
                name: "Rhs".to_owned(),
                ty: self.swift_type(rhs, span)?,
            });
        }
        if let TraitId::Std(StdTrait::Binary(_) | StdTrait::Unary(_)) = trait_id {
            let Some(output) = implementation.associated_types.iter().find(|associated| {
                associated.id == AssociatedTypeId::Std(StdAssociatedType::Output)
            }) else {
                self.error(
                    place,
                    "rydshift: an impl of an operator without its `Output`",
                );
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: "Output".to_owned(),
                ty: self.swift_type(&output.ty, span)?,
            });
            // Generic code drops what the operator gives through its witness.
            members.push(self.given_drop_member(StdAssociatedType::Output, &output.ty, place)?);
        }
        // An `Ord` impl's defaults compare by the crate's `PartialOrd` of the same type.
        if trait_id == TraitId::Std(StdTrait::Ord) {
            members.push(Declaration::TypeAlias {
                name: "Comparing".to_owned(),
                ty: self.partial_ord_witness(implementation, place)?,
            });
        }
        members.extend(self.standard_members(implementation, trait_id, place)?);
        Some(members)
    }

    /// What `make` makes where the bounds of `implementation` are in scope, as they are in its
    /// witness, with the constants, the layouts and the glues the witness is generic at.
    pub(super) fn impl_scoped<Made>(
        &self,
        implementation: &'ir Impl,
        make: impl FnOnce() -> Made,
    ) -> Made {
        let generics = &implementation.generics;
        let bounds = self
            .bounds
            .replace(generics.bounds.iter().cloned().enumerate().collect());
        let pinned = self.pinned.replace(generics.projections.clone());
        let functions = self.erased.replace(erased(generics, ErasedOf::Parent));
        let dropping = self.dropping.replace(Vec::new());
        let layouts = self.layouts.replace(LayoutScope::Witness(
            self.witness_needs(implementation.symbol),
        ));
        let glues = self.held_glues.replace(self.witness_glues(implementation));
        let consts = self.consts.replace(self.witness_consts(implementation));
        let projected = self
            .projected
            .replace(self.witness_projected(implementation));
        let made = make();
        self.projected.replace(projected);
        self.bounds.replace(bounds);
        self.pinned.replace(pinned);
        self.erased.replace(functions);
        self.dropping.replace(dropping);
        self.layouts.replace(layouts);
        self.held_glues.replace(glues);
        self.consts.replace(consts);
        made
    }
}
