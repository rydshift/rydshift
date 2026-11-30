//! Apple's bindings: what a call of one is, and how each value crosses between Rust and Swift.

mod adapting;
mod call;
mod conformer;
mod conversion;
mod given;
mod lookup;
mod opaque;
mod operation;
mod protocol;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, TyKind};
use rustc_span::Span;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use crate::resolve::Resolver;
use crate::resolve::host::attribute::{AppleItem, HostItem};
use crate::resolve::selection::std_trait_def;

impl<'tcx> Resolver<'tcx> {
    /// The Swift type `kind` is, of the struct `def_id`. Swift's global-actor types are sendable
    /// handles: their isolated operations still run on the actor.
    pub(super) fn swift_type(
        &self,
        def_id: DefId,
        kind: SwiftHostType,
        args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Type {
        // A structure of the platform's is at the arguments of the struct that stands for it.
        let kind = match kind {
            SwiftHostType::Structure {
                path, availability, ..
            } => {
                // An argument at a parameter such a protocol bounds is what conforms for it.
                let declared = GenericArgs::identity_for_item(self.tcx, def_id);
                let mut arguments = Vec::new();
                let mut conforming = Vec::new();
                for (param, argument) in declared.types().zip(args.types()) {
                    let bounding = match param.kind() {
                        TyKind::Param(param) => self.param_conformance(def_id, *param),
                        _ => None,
                    };
                    let resolved = self.resolve_type(argument, span);
                    arguments.push(match (bounding, &resolved) {
                        (Some(trait_def), Type::Parameter(_) | Type::Projection { .. }) => {
                            self.content(trait_def, argument, span).unwrap_or(resolved)
                        }
                        _ => resolved,
                    });
                    conforming.push(bounding.and_then(|trait_def| self.symbol_of(trait_def)));
                }
                SwiftHostType::Structure {
                    path,
                    availability,
                    arguments,
                    conforming,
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
}
