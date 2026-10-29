//! Apple's bindings: what a call of one is, and how each value crosses between Rust and Swift.

mod adapting;
mod call;
mod conversion;
mod lookup;
mod opaque;
mod protocol;

use rustc_hir::def_id::DefId;
use rustc_infer::infer::TyCtxtInferExt;
use rustc_middle::ty::TypingEnv;
use rustc_span::Span;
use rustc_trait_selection::traits::type_known_to_meet_bound_modulo_regions;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::{Isolation, SwiftHostType};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use crate::resolve::Resolver;
use crate::resolve::selection::std_trait_def;

impl Resolver<'_> {
    /// The Swift type `kind` is, of the struct `def_id`. A class of the main actor is held only
    /// by the thread that made it, which the main actor runs on, so its struct is not `Send`.
    pub(super) fn swift_type(&self, def_id: DefId, kind: SwiftHostType, span: Span) -> Type {
        if let SwiftHostType::Class {
            path,
            isolation: Isolation::MainActor,
            ..
        }
        | SwiftHostType::Existential {
            path,
            isolation: Isolation::MainActor,
            ..
        } = &kind
            && self.is_send(def_id)
        {
            self.error(
                span,
                format!(
                    "rydshift: `{}` is of the main actor, which no other thread may hold, and `{}` is `Send`",
                    path.written(),
                    self.tcx.def_path_str(def_id)
                ),
            );
            return Type::Never;
        }
        Type::Host(Box::new(HostType::Swift(kind)))
    }

    /// Whether the struct `def_id` is `Send`.
    fn is_send(&self, def_id: DefId) -> bool {
        let ty = self
            .tcx
            .type_of(def_id)
            .instantiate_identity()
            .skip_normalization();
        let typing_env = TypingEnv::fully_monomorphized();
        let (infcx, param_env) = self.tcx.infer_ctxt().build_with_typing_env(typing_env);
        std_trait_def(self.tcx, StdTrait::Send).is_some_and(|send| {
            type_known_to_meet_bound_modulo_regions(&infcx, param_env, ty, send)
        })
    }
}
