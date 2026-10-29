//! Apple's bindings: what a call of one is, and how each value crosses between Rust and Swift.

mod adapting;
mod call;
mod conversion;
mod given;
mod lookup;
mod opaque;
mod protocol;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_infer::infer::TyCtxtInferExt;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, TyKind, TypingEnv};
use rustc_span::Span;
use rustc_trait_selection::traits::type_known_to_meet_bound_modulo_regions;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::{Isolation, SwiftHostType};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use crate::resolve::Resolver;
use crate::resolve::host::attribute::{AppleItem, HostItem};
use crate::resolve::selection::std_trait_def;

impl<'tcx> Resolver<'tcx> {
    /// The Swift type `kind` is, of the struct `def_id`. A class of the main actor is held only
    /// by the thread that made it, which the main actor runs on, so its struct is not `Send`.
    pub(super) fn swift_type(
        &self,
        def_id: DefId,
        kind: SwiftHostType,
        args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Type {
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
        // A structure of the platform's is at the arguments of the struct that stands for it.
        let kind = match kind {
            SwiftHostType::Structure {
                path, availability, ..
            } => {
                // What a builder makes of each argument, where its parameter is a protocol's with
                // builders.
                let declared = GenericArgs::identity_for_item(self.tcx, def_id);
                let built = declared
                    .types()
                    .map(|param| match param.kind() {
                        TyKind::Param(param) => self.param_builder(def_id, *param),
                        _ => None,
                    })
                    .collect();
                SwiftHostType::Structure {
                    path,
                    availability,
                    arguments: args.types().map(|ty| self.resolve_type(ty, span)).collect(),
                    built,
                }
            }
            SwiftHostType::Pending { .. } => {
                let Some(output) = args.types().next() else {
                    self.error(
                        span,
                        "rydshift: a `pending` struct gives what its one type parameter is",
                    );
                    return Type::Never;
                };
                SwiftHostType::Pending {
                    output: self.resolve_type(output, span),
                }
            }
            SwiftHostType::Class { .. }
            | SwiftHostType::Existential { .. }
            | SwiftHostType::Error
            | SwiftHostType::Platform
            | SwiftHostType::MainThread
            | SwiftHostType::Available(_)
            | SwiftHostType::Opaque { .. } => kind,
        };
        Type::Host(Box::new(HostType::Swift(kind)))
    }

    /// Whether the impl `impl_id` is the `Future` or the `Drop` of a future of what Swift awaits,
    /// which are the runtime's future's own: nothing of either is translated, and a proof of its
    /// `Future` is the runtime's.
    pub(in crate::resolve) fn is_pending_impl(&self, impl_id: DefId) -> bool {
        let tcx = self.tcx;
        if !matches!(tcx.def_kind(impl_id), DefKind::Impl { of_trait: true }) {
            return false;
        }
        let Some(trait_ref) = tcx.impl_opt_trait_ref(impl_id) else {
            return false;
        };
        let implemented = Some(trait_ref.skip_binder().def_id);
        let self_ty = tcx
            .type_of(impl_id)
            .instantiate_identity()
            .skip_normalization();
        (std_trait_def(tcx, StdTrait::Future) == implemented
            || std_trait_def(tcx, StdTrait::Drop) == implemented)
            && matches!(
                self_ty.kind(),
                TyKind::Adt(adt, _) if matches!(
                    self.host_item(adt.did()),
                    Some(HostItem::Apple(AppleItem::Type(SwiftHostType::Pending { .. })))
                )
            )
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
