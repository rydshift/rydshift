//! The structs and enums of the crate whose values cross field by field, and which a handle
//! could hold where they do not.

use rustc_hir::def::{CtorKind, DefKind};
use rustc_middle::ty::{AdtDef, Ty, VariantDef};
use rydshift_ir::island::classification::{Fields, Record, RecordShape, Why};
use rydshift_ir::symbol::SymbolId;

use super::super::home::place;
use super::{Crosser, Refused, Walked, is_generic};

impl<'tcx> Crosser<'_, 'tcx> {
    /// The fields of a variant as a pattern names them, each checked to cross.
    fn fields(&mut self, variant: &VariantDef, walked: &mut Walked) -> Result<Fields, Refused> {
        let tcx = self.tcx();
        for field in &variant.fields {
            self.value(
                tcx.type_of(field.did)
                    .instantiate_identity()
                    .skip_normalization(),
                walked,
            )?;
        }
        Ok(match variant.ctor_kind() {
            Some(CtorKind::Const) => Fields::Unit,
            Some(CtorKind::Fn) => Fields::Tuple(variant.fields.len()),
            None => Fields::Named(
                variant
                    .fields
                    .iter()
                    .map(|field| field.ident(tcx).to_string())
                    .collect(),
            ),
        })
    }

    /// The struct or enum of the crate `adt` is, when a handle could hold its values: one that
    /// is generic over no type, declared in a module.
    pub(super) fn holdable(&self, adt: AdtDef<'tcx>) -> Option<SymbolId> {
        let tcx = self.tcx();
        let local = adt.did().as_local()?;
        (!is_generic(tcx, local) && tcx.def_kind(tcx.local_parent(local)) == DefKind::Mod)
            .then(|| self.resolver.symbol_of(adt.did()))
            .flatten()
    }

    /// A struct or an enum of the crate, as a value that crosses field by field. Where it does
    /// not, its values could cross by their handles were they kept in the island.
    pub(super) fn record(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let seed = self.holdable(adt);
        self.record_fields(ty, adt, walked)
            .map_err(|refused| refused.seeding(seed))
    }

    fn record_fields(
        &mut self,
        ty: Ty<'tcx>,
        adt: AdtDef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        let refused = |why| Refused::of(ty, Some(why));
        let Some(local) = adt.did().as_local() else {
            return Err(Refused::of(ty, None));
        };
        if adt.is_union() {
            return Err(Refused::of(ty, None));
        }
        if is_generic(tcx, local) {
            return Err(refused(Why::Generic));
        }
        if adt.destructor(tcx).is_some() {
            return Err(refused(Why::Destructor));
        }
        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
            return Err(Refused::of(ty, None));
        };
        walked.records.insert(symbol);
        // A type holds itself only behind a box or in a collection, so each value of it is
        // finite and its codec reaches its own type only as a value is written or read. Whether
        // it crosses is decided where its walk began.
        if self.records.contains_key(&symbol) || self.walking.contains(&adt.did()) {
            return Ok(());
        }
        let module = tcx.local_parent(local);
        if tcx.def_kind(module) != DefKind::Mod {
            return Err(refused(Why::Local));
        }
        let place = place(tcx, module, self.shared)
            .map_err(|reason| refused(Why::Unplaced(Box::new(reason))))?;
        self.walking.push(adt.did());
        let shape = if adt.is_enum() {
            adt.variants()
                .iter()
                .map(|variant| Ok((variant.name.to_string(), self.fields(variant, walked)?)))
                .collect::<Result<Vec<(String, Fields)>, Refused>>()
                .map(RecordShape::Enum)
        } else {
            self.fields(adt.non_enum_variant(), walked)
                .map(RecordShape::Struct)
        };
        self.walking.pop();
        self.records.insert(
            symbol,
            Record {
                name: tcx.item_ident(local).to_string(),
                place,
                shape: shape?,
            },
        );
        Ok(())
    }
}
