//! The types of a worker's messages, read where the worker is spawned and where a function
//! becomes a value of the type a worker is spawned with, and the records their codecs keep. A
//! place whose messages or function its generic function's type parameters choose is written for
//! each instance of that function (`instances.rs`).

use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::expression::Expression;
use rydshift_ir::host::web::workers::{
    WorkerEntry, WorkerFunction, WorkerInstance, WorkerInstances, WorkerRuns,
};

use super::messages::{Handed, MessageCx, Messages, uncopied_message};
use crate::resolve::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The messages of a worker spawned with the type arguments `generic_args`: what it is
    /// sent, then what it sends. The function it runs is the one the value handed is, which the
    /// module written beside each place a function becomes one names.
    pub(super) fn worker_entry(
        &self,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<WorkerEntry> {
        let resolver = self.resolver;
        let mut messages = generic_args.types();
        let (Some(sent), Some(answered)) = (messages.next(), messages.next()) else {
            resolver.error(span, "rydshift: a worker without the types of its messages");
            return None;
        };
        // Messages the type parameters around the spawn choose cross by the codecs the function
        // is handed of them, which each call of it hands (`layouts/codecs.rs`).
        let handed = if sent.has_param() || answered.has_param() {
            resolver.demand_codecs(self.instanced_owner(), vec![sent, answered]);
            Handed::Codecs
        } else {
            Handed::No
        };
        self.reported_entry(sent, answered, handed, span)
    }

    /// Where this body reads a message's type.
    pub(in crate::resolve) fn message_cx(&self, handed: Handed) -> MessageCx<'_, 'tcx> {
        MessageCx {
            resolver: self.resolver,
            typing_env: self.typing_env,
            owner: self.owner,
            handed,
        }
    }

    /// The entry of messages `sent` and `answered`, each part of which crosses, or the error of
    /// the first part that does not.
    fn reported_entry(
        &self,
        sent: Ty<'tcx>,
        answered: Ty<'tcx>,
        handed: Handed,
        span: Span,
    ) -> Option<WorkerEntry> {
        let resolver = self.resolver;
        let messages = self.message_cx(handed);
        let mut walk = Messages::new();
        for message in [sent, answered] {
            let Some(uncopied) = messages.uncopied(message, &mut walk, span) else {
                continue;
            };
            resolver.error(span, uncopied_message(uncopied, message));
            return None;
        }
        Some(WorkerEntry {
            sent: self.ty(sent, span),
            answered: self.ty(answered, span),
            proofs: walk.proofs,
        })
    }

    /// The entry of a worker spawned with a function of the type `pointer`, where it is the type
    /// a worker is spawned with and its messages cross: no worker can be spawned with a value of
    /// any other, as `worker_entry` reports at the spawn.
    fn pointer_entry(&self, pointer: Ty<'tcx>, span: Span) -> Option<WorkerEntry> {
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(pointer.fn_sig(tcx));
        let TyKind::Adt(_, scope) = signature.inputs().first()?.kind() else {
            return None;
        };
        let mut messages = scope.types();
        let (sent, answered) = (messages.next()?, messages.next()?);
        let messages = self.message_cx(Handed::No);
        let mut walk = Messages::new();
        if [sent, answered]
            .into_iter()
            .any(|message| messages.uncopied(message, &mut walk, span).is_some())
        {
            return None;
        }
        Some(WorkerEntry {
            sent: self.ty(sent, span),
            answered: self.ty(answered, span),
            proofs: walk.proofs,
        })
    }

    /// What the module written for a worker function decodes, encodes and runs, where `pointer`,
    /// the type the value of `source` is made, is the type a worker is spawned with: written
    /// once, or for each instance of the generic function around the place where its type
    /// parameters choose the function or its messages.
    pub(in crate::resolve) fn reified_worker(
        &mut self,
        pointer: Ty<'tcx>,
        source: ExprId,
        span: Span,
    ) -> Option<Box<WorkerFunction>> {
        if !matches!(pointer.kind(), TyKind::FnPtr(..)) {
            return None;
        }
        rydshift_ir::host::web::workers::WorkerEntry::messages(&self.ty(pointer, span))?;
        let value = self.strip_scopes(source);
        let source_ty = self.thir[value].ty;
        if !(pointer.has_param() || source_ty.has_param()) {
            return self
                .pointer_entry(pointer, span)
                .map(|entry| Box::new(WorkerFunction::Written(entry)));
        }
        let owner = self.instanced_owner();
        let owner_symbol = self.resolver.symbol_of(owner);
        let mut instances = Vec::new();
        for arguments in self.owner_instances(owner) {
            let Some(entry) = self.pointer_entry(self.at_instance(pointer, arguments), span) else {
                continue;
            };
            let runs = match source_ty.kind() {
                // A closure written in the function is handed what a call of the function at
                // this instance hands it.
                TyKind::Closure(..) => {
                    let Some(symbol) = owner_symbol else {
                        continue;
                    };
                    WorkerRuns::Closure {
                        enclosing: Box::new(self.function_call(symbol, owner, arguments, span)),
                    }
                }
                _ => {
                    let concrete = self.at_instance(source_ty, arguments);
                    self.resolver.record_valued_owner(self.owner);
                    WorkerRuns::Function(Box::new(Expression {
                        kind: self.function_named(value, concrete, span),
                        ty: self.ty(concrete, span),
                        span: self.resolver.span(span),
                    }))
                }
            };
            instances.push(WorkerInstance {
                key: self.instance_key(arguments, span),
                entry,
                runs,
            });
        }
        let (keyed_by, consts) = self.instance_keyed_by(owner, span);
        Some(Box::new(WorkerFunction::Instances(WorkerInstances {
            keyed_by,
            consts,
            instances,
        })))
    }
}
