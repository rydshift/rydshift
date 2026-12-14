//! The closures of the crate a worker's message may hold. A closure crosses as what it captured
//! and the function of its captures that makes it, which its module registers, so the closures
//! that may cross are those a message's type or a codec handed to generic code names
//! (`host/web/messages.rs`), and those an `impl Trait` the crate gives hides, which code of
//! another crate may send.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_hir::{OpaqueTyOrigin, RpitContext};
use rustc_middle::ty::{Ty, TyKind, TypeVisitableExt};
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::host::web::workers::{
    ClosureInstances, EnclosingInstance, LinkedClosureInstances, LinkedValueInstances,
    ValueInstances,
};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::symbol::SymbolId;

use super::Resolver;
use super::body::BodyResolver;

impl Resolver<'_> {
    /// Records that a worker's message may hold a value of the closure `closure`, which the body
    /// of `found_in`, where there is one, found.
    pub(in crate::resolve) fn record_crossing_closure(
        &self,
        closure: DefId,
        found_in: Option<DefId>,
    ) {
        if let Some(local) = closure.as_local() {
            self.crossing_closures.borrow_mut().insert(local);
            return;
        }
        let mut linked = self.linked_crossing.borrow_mut();
        if let Some(found_in) = found_in.and_then(DefId::as_local)
            && !linked.iter().any(|(known, _)| *known == closure)
        {
            linked.push((closure, found_in));
        }
    }

    /// Records where the closure `closure` is written, as its expression's span.
    pub(in crate::resolve) fn record_closure_span(&self, closure: LocalDefId, span: SpanId) {
        self.closure_spans.borrow_mut().insert(closure, span);
    }

    /// Records each closure an `impl Trait` of the crate hides, which code of another crate may
    /// send: before the instances of the closures that cross are listed, as each is one of them.
    pub(in crate::resolve) fn record_hidden_closures(&self) {
        let tcx = self.tcx;
        // Every definition of the crate, as the `impl Trait` a function returns is no item of it.
        for opaque in tcx
            .iter_local_def_id()
            .filter(|def_id| tcx.def_kind(*def_id) == DefKind::OpaqueTy)
        {
            // What a trait's method returns hides a type only where the trait writes its body.
            let declared_alone = match tcx.opaque_ty_origin(opaque) {
                OpaqueTyOrigin::FnReturn {
                    parent,
                    in_trait_or_impl,
                }
                | OpaqueTyOrigin::AsyncFn {
                    parent,
                    in_trait_or_impl,
                } => {
                    in_trait_or_impl == Some(RpitContext::Trait)
                        && !tcx.defaultness(parent).has_value()
                }
                OpaqueTyOrigin::TyAlias { .. } => false,
            };
            if declared_alone {
                continue;
            }
            let hidden = tcx
                .type_of(opaque)
                .instantiate_identity()
                .skip_normalization();
            for part in hidden.walk().filter_map(|part| part.as_type()) {
                if let TyKind::Closure(closure, _) | TyKind::CoroutineClosure(closure, _) =
                    part.kind()
                {
                    self.record_crossing_closure(*closure, None);
                }
            }
        }
    }

    /// Where each closure a worker's message may hold is written, in order.
    pub(in crate::resolve) fn crossing_closure_spans(&self) -> Vec<SpanId> {
        let spans = self.closure_spans.borrow();
        let mut crossing: Vec<SpanId> = self
            .crossing_closures
            .borrow()
            .iter()
            .filter_map(|closure| spans.get(closure).copied())
            .collect();
        crossing.sort_by_key(|span| span.index);
        crossing.dedup();
        crossing
    }

    /// Records that `owner` makes the function `ty` names a value at `span`: where `owner` is
    /// generic, one that names none of its parameters is the same value at every instance, and
    /// any other is registered for each.
    pub(in crate::resolve) fn record_function_value(
        &self,
        owner: DefId,
        ty: Ty<'_>,
        span: rustc_span::Span,
    ) {
        let tcx = self.tcx;
        let root = tcx.typeck_root_def_id(owner);
        if ty.has_non_region_param() || !tcx.def_kind(root).is_fn_like() {
            self.record_valued_owner(owner);
            return;
        }
        if tcx.generics_of(root).requires_monomorphization(tcx) {
            let span = self.span(span);
            self.plain_values.borrow_mut().insert(span);
        }
    }

    /// Where each function value of generic code that names none of the code's parameters is
    /// made, in order.
    pub(in crate::resolve) fn plain_value_spans(&self) -> Vec<SpanId> {
        let mut spans: Vec<SpanId> = self.plain_values.borrow().iter().copied().collect();
        spans.sort_by_key(|span| span.index);
        spans
    }

    /// Records that `owner`, where it is generic, makes a function a value.
    pub(in crate::resolve) fn record_valued_owner(&self, owner: DefId) {
        let tcx = self.tcx;
        let root = tcx.typeck_root_def_id(owner);
        if let Some(local) = root.as_local()
            && tcx.generics_of(root).requires_monomorphization(tcx)
        {
            self.valued_owners.borrow_mut().insert(local);
        }
    }

    /// Each closure written in a generic function that a worker's message may hold, with the
    /// instances rustc makes of the function, which its module registers it for.
    fn closure_instances(&self, listed: &[ClosureInstances]) -> Vec<ClosureInstances> {
        let tcx = self.tcx;
        let closures: Vec<LocalDefId> = self.crossing_closures.borrow().iter().copied().collect();
        let mut found = Vec::new();
        for closure in closures {
            let owner = tcx.typeck_root_def_id(closure.to_def_id());
            let span_id = self.closure_spans.borrow().get(&closure).copied();
            let (Some(span_id), Some(enclosing)) = (span_id, self.symbol_of(owner)) else {
                continue;
            };
            if listed.iter().any(|known| known.span == span_id) {
                continue;
            }
            let Some((keyed_by, consts, instances)) =
                self.enclosing_instances(owner, tcx.def_span(closure))
            else {
                continue;
            };
            found.push(ClosureInstances {
                span: span_id,
                key: super::item_path(tcx, closure.to_def_id()),
                keyed_by,
                consts,
                instances,
                enclosing,
                captured: None,
            });
        }
        found
    }

    /// The instances of each closure of generic code a worker's message may hold, of this crate
    /// and of the crates it links, listed until a pass of the codecs over the demands those
    /// instances add reaches no closure more: one the codecs reach is listed as one a message's
    /// type names is.
    pub(in crate::resolve) fn crossing_instances(
        &self,
    ) -> (Vec<ClosureInstances>, Vec<LinkedClosureInstances>) {
        let mut listed = Vec::new();
        let mut linked = Vec::new();
        loop {
            let found = self.closure_instances(&listed);
            let found_linked = self.linked_closure_instances(&linked);
            listed.extend(found);
            linked.extend(found_linked);
            let known = (
                self.crossing_closures.borrow().len(),
                self.linked_crossing.borrow().len(),
            );
            self.walk_codecs();
            let reached = (
                self.crossing_closures.borrow().len(),
                self.linked_crossing.borrow().len(),
            );
            if reached == known {
                break;
            }
        }
        listed.sort_by_key(|closure| closure.span.index);
        (listed, linked)
    }

    /// Each closure of a linked crate's generic function that a worker's message may hold, with
    /// the instances of the function this crate makes, resolved in the body that found it.
    fn linked_closure_instances(
        &self,
        listed: &[LinkedClosureInstances],
    ) -> Vec<LinkedClosureInstances> {
        let tcx = self.tcx;
        let linked: Vec<(DefId, LocalDefId)> = self.linked_crossing.borrow().clone();
        let mut found = Vec::new();
        for (closure, found_in) in linked {
            if listed
                .iter()
                .any(|known| known.key == super::item_path(tcx, closure))
            {
                continue;
            }
            let owner = tcx.typeck_root_def_id(closure);
            if !tcx.generics_of(owner).requires_monomorphization(tcx) {
                continue;
            }
            let Some(symbol) = self.symbol_of(owner) else {
                continue;
            };
            // A body rustc cannot build is reported where it is resolved.
            let Ok((thir, _)) = tcx.thir_body(found_in) else {
                continue;
            };
            let thir = thir.borrow();
            let _owner = self.enter(found_in.to_def_id());
            let body = BodyResolver::new(self, &thir, found_in.to_def_id());
            let span = tcx.def_span(closure);
            let instances = body
                .owner_instances(owner)
                .into_iter()
                .map(|arguments| EnclosingInstance {
                    key: body.instance_key(arguments, span),
                    enclosing: body.function_call(symbol, owner, arguments, span),
                })
                .collect();
            found.push(LinkedClosureInstances {
                key: super::item_path(tcx, closure),
                instances,
            });
        }
        found
    }

    /// Each generic function that makes a function a value, with the instances rustc makes of
    /// it, where the crate spawns a worker whose message may hold that value.
    pub(in crate::resolve) fn value_instances(&self) -> Vec<ValueInstances> {
        // A library's values may be sent by a crate that links it, whose messages it never sees.
        let library = self.tcx.entry_fn(()).is_none();
        if !self.messages_walked.get() && !library {
            return Vec::new();
        }
        let tcx = self.tcx;
        let owners: Vec<LocalDefId> = self.valued_owners.borrow().iter().copied().collect();
        let mut found: Vec<ValueInstances> = owners
            .into_iter()
            .filter_map(|owner| {
                let function = self.symbol_of(owner.to_def_id())?;
                let (keyed_by, consts, instances) =
                    self.enclosing_instances(owner.to_def_id(), tcx.def_span(owner))?;
                Some(ValueInstances {
                    function,
                    keyed_by,
                    consts,
                    instances,
                })
            })
            .collect();
        found.sort_by_key(|values| values.function);
        found
    }

    /// Each generic function of a linked crate that registers the values it makes, with the
    /// instances of it this crate makes, where the crate walks a worker's message.
    pub(in crate::resolve) fn linked_value_instances(&self) -> Vec<LinkedValueInstances> {
        let tcx = self.tcx;
        let Some(found_in) = self.messages_owner.get() else {
            return Vec::new();
        };
        let valued: Vec<SymbolId> = self
            .linked_crates
            .iter()
            .flat_map(|linked| &linked.value_instances)
            .map(|values| values.function)
            .collect();
        if valued.is_empty() || tcx.dcx().has_errors().is_some() {
            return Vec::new();
        }
        let mut owners: Vec<(DefId, Vec<rustc_middle::ty::GenericArgsRef<'_>>)> = Vec::new();
        for unit in tcx.collect_and_partition_mono_items(()).codegen_units {
            for item in unit.items().keys() {
                let rustc_middle::mono::MonoItem::Fn(instance) = item else {
                    continue;
                };
                let root = tcx.typeck_root_def_id(instance.def_id());
                if root.is_local()
                    || !self
                        .symbol_of(root)
                        .is_some_and(|symbol| valued.contains(&symbol))
                {
                    continue;
                }
                let count = tcx.generics_of(root).count();
                let Some(own) = instance.args.get(..count) else {
                    continue;
                };
                let own = tcx.mk_args(own);
                match owners.iter_mut().find(|(known, _)| *known == root) {
                    Some((_, instances)) if !instances.contains(&own) => instances.push(own),
                    Some(_) => {}
                    None => owners.push((root, vec![own])),
                }
            }
        }
        // A body rustc cannot build is reported where it is resolved.
        let Ok((thir, _)) = tcx.thir_body(found_in) else {
            return Vec::new();
        };
        let thir = thir.borrow();
        let _owner = self.enter(found_in.to_def_id());
        let body = BodyResolver::new(self, &thir, found_in.to_def_id());
        owners
            .into_iter()
            .filter_map(|(owner, arguments)| {
                let function = self.symbol_of(owner)?;
                let span = tcx.def_span(owner);
                Some(LinkedValueInstances {
                    function,
                    instances: arguments
                        .into_iter()
                        .map(|arguments| EnclosingInstance {
                            key: body.instance_key(arguments, span),
                            enclosing: body.function_call(function, owner, arguments, span),
                        })
                        .collect(),
                })
            })
            .collect()
    }

    /// The instances rustc makes of `owner`, a generic function of the crate, each with its key
    /// and the call of the function at it, and what keys one as the program runs.
    fn enclosing_instances(
        &self,
        owner: DefId,
        span: rustc_span::Span,
    ) -> Option<(LayoutSite, Vec<GenericParamId>, Vec<EnclosingInstance>)> {
        let tcx = self.tcx;
        if !tcx.generics_of(owner).requires_monomorphization(tcx) {
            return None;
        }
        let (local, symbol) = (owner.as_local()?, self.symbol_of(owner)?);
        // A body rustc cannot build is reported where it is resolved.
        let (thir, _) = tcx.thir_body(local).ok()?;
        let thir = thir.borrow();
        let _owner = self.enter(owner);
        let body = BodyResolver::new(self, &thir, owner);
        let instances = body
            .owner_instances(owner)
            .into_iter()
            .map(|arguments| EnclosingInstance {
                key: body.instance_key(arguments, span),
                enclosing: body.function_call(symbol, owner, arguments, span),
            })
            .collect();
        let (keyed_by, consts) = body.instance_keyed_by(owner, span);
        Some((keyed_by, consts, instances))
    }

    /// Reports each closure written in a generic function that only settling the codecs found a
    /// worker's message may hold, after the instances it would be registered for were taken.
    pub(in crate::resolve) fn refuse_late_closures(
        &self,
        registered: &[ClosureInstances],
        linked: &[LinkedClosureInstances],
    ) {
        let tcx = self.tcx;
        // One of a linked crate is reported where the body that found it is.
        for (closure, found_in) in self.linked_crossing.borrow().iter() {
            let owner = tcx.typeck_root_def_id(*closure);
            let key = super::item_path(tcx, *closure);
            if tcx.generics_of(owner).requires_monomorphization(tcx)
                && !linked.iter().any(|known| known.key == key)
            {
                self.error(
                    tcx.def_span(*found_in),
                    "rydshift: a closure written in generic code reaches a worker's message only through a type another generic function chooses, which is known too late to register it",
                );
            }
        }
        let spans = self.closure_spans.borrow();
        for closure in self.crossing_closures.borrow().iter() {
            let owner = tcx.typeck_root_def_id(closure.to_def_id());
            let Some(span) = spans.get(closure) else {
                continue;
            };
            if tcx.generics_of(owner).requires_monomorphization(tcx)
                && !registered.iter().any(|known| known.span == *span)
            {
                self.error(
                    tcx.def_span(*closure),
                    "rydshift: a closure written in generic code reaches a worker's message only through a type another generic function chooses, which is known too late to register it",
                );
            }
        }
    }
}
