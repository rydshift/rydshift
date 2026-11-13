//! What a worker's message copies an object the standard library's `From` makes by: the impl of
//! `From` of a value for a box of an object that may be sent to another thread makes that object
//! of the value, which crosses as itself where every part of it does.

use rustc_middle::ty::{TraitRef as RustTraitRef, TyKind};
use rustc_span::{Span, sym};
use rydshift_ir::coercion::ObjectCopy;

use super::ProofCx;
use crate::resolve::host::web::messages::{Handed, MessageCx, Messages};

impl<'tcx> ProofCx<'_, 'tcx> {
    /// What a worker's message copies the object `selected` makes by, where it is the standard
    /// library's `From` of a value for a box of an object of `Send`.
    pub(super) fn object_copy(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<Box<ObjectCopy>> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::From) != Some(selected.def_id) {
            return None;
        }
        let TyKind::Dynamic(predicates, ..) = selected.self_ty().boxed_ty()?.kind() else {
            return None;
        };
        let send = tcx.get_diagnostic_item(sym::Send)?;
        if !predicates.auto_traits().any(|auto| auto == send) {
            return None;
        }
        let source = selected.args.types().nth(1)?;
        let messages = MessageCx {
            resolver: self.resolver,
            typing_env: self.typing_env,
            owner: self.owner,
            handed: Handed::No,
        };
        let mut walk = Messages::new();
        if messages.uncopied(source, &mut walk, span).is_some() {
            return None;
        }
        Some(Box::new(ObjectCopy {
            proofs: walk.proofs,
        }))
    }
}
