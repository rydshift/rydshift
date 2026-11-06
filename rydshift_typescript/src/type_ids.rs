//! A `TypeId`, which the TypeScript runtime holds as rustc's hash written as text: compared and
//! copied as Rust's is, but hashed, ordered and written otherwise, so an item that does any of
//! those is refused at its name.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::item::Item;
use rydshift_ir::references::{References, item_symbols};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use super::TsCodegen;

/// Whether a walk met a proof that hashes, orders or writes a `TypeId`.
#[derive(Default)]
struct TypeIdUses {
    met: bool,
}

impl References for TypeIdUses {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn proof(&mut self, proof: &Proof) {
        self.met |= proof.trait_ref.self_ty.peel_references()
            == &Type::Std(StdType::TypeId, Vec::new())
            && matches!(
                proof.trait_ref.trait_id,
                TraitId::Std(
                    StdTrait::Hash | StdTrait::PartialOrd | StdTrait::Ord | StdTrait::Fmt(_)
                )
            );
    }
}

impl TsCodegen<'_, '_> {
    pub(crate) fn reject_type_id_uses(&self, item: &Item) {
        let mut uses = TypeIdUses::default();
        item_symbols(item, &mut uses);
        if uses.met
            && let Some(span) = self.symbol_span(item.symbol())
        {
            self.error(
                span,
                "rydshift: the TypeScript back end does not translate a `TypeId`'s hash, order or formatting",
            );
        }
    }
}
