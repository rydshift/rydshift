//! The payloads of `io::Error` that cross to the crate's island as their values, each with the
//! proof of the box of an error the program makes its object as.

use rustc_middle::ty::{self, ExistentialPredicateStableCmpExt, TraitRef, Ty};
use rustc_span::sym;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::island::payloads::IslandPayload;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SymbolId;

use super::Resolver;
use super::selection::std_trait_def;

impl<'tcx> Resolver<'tcx> {
    /// Each of `payloads` with the proof of `From<T> for Box<dyn Error + Send + Sync>`, the box
    /// `io::Error::new` makes, made before the layouts settle, as the proof demands the layout
    /// the object keeps.
    pub(super) fn island_payloads(
        &self,
        payloads: &[(SymbolId, TypeIdentity)],
    ) -> Vec<IslandPayload> {
        let tcx = self.tcx;
        if payloads.is_empty() {
            return Vec::new();
        }
        let (Some(from), Some(error), Some(send), Some(sync)) = (
            tcx.get_diagnostic_item(sym::From),
            std_trait_def(tcx, StdTrait::Error),
            tcx.get_diagnostic_item(sym::Send),
            tcx.get_diagnostic_item(sym::Sync),
        ) else {
            self.error(
                tcx.def_span(rustc_hir::def_id::CRATE_DEF_ID),
                "rydshift: the payloads of `io::Error` cross without the standard library's `From` and `Error`",
            );
            return Vec::new();
        };
        let mut predicates = vec![
            ty::ExistentialPredicate::Trait(ty::ExistentialTraitRef::new(
                tcx,
                error,
                std::iter::empty::<ty::GenericArg<'tcx>>(),
            )),
            ty::ExistentialPredicate::AutoTrait(send),
            ty::ExistentialPredicate::AutoTrait(sync),
        ];
        predicates.sort_by(|left, right| left.stable_cmp(tcx, right));
        let predicates: Vec<_> = predicates.into_iter().map(ty::Binder::dummy).collect();
        let object = Ty::new_dynamic(
            tcx,
            tcx.mk_poly_existential_predicates(&predicates),
            tcx.lifetimes.re_static,
        );
        let boxed = Ty::new_box(tcx, object);
        payloads
            .iter()
            .filter_map(|(symbol, identity)| {
                let Some(def_id) = self.def_id_of(*symbol) else {
                    self.error(
                        tcx.def_span(rustc_hir::def_id::CRATE_DEF_ID),
                        "rydshift: the payload of an `io::Error` is a type the crate does not name",
                    );
                    return None;
                };
                let span = tcx.def_span(def_id);
                let ty = tcx
                    .type_of(def_id)
                    .instantiate_identity()
                    .skip_normalization();
                self.gather_proofs_of(def_id, ty, span);
                let selected = TraitRef::new(tcx, from, [boxed, ty]);
                Some(IslandPayload {
                    symbol: *symbol,
                    identity: *identity,
                    boxed: self.proof_in(def_id, selected, span),
                    span: self.span(span),
                })
            })
            .collect()
    }
}
