//! The trait a future crosses by: one method, which polls it with what wakes its task in place of a
//! context. The module of island values has it, with the future it polls, which either side makes
//! of one of its own, the future of what it polls, which either side makes of the other's, and the
//! future of what another gives once something is made of it.
//! What wakes a task is a closure, which crosses as any function does, so a waker the other side
//! holds is never the same as another (`Waker::will_wake`).

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    self, IsRigid, Ty, TyCtxt, TypeFoldable, TypeFolder, TypeSuperFoldable, Upcast,
};
use rydshift_ir::island::shim::values::{AWAITED, MAPPED, POLLED, POLLED_OUTPUT, POLLS};

use super::super::values::is_values_module;
use super::Helper;
use super::shapes::{Form, FutureHolder, Way, form, future_trait};
use super::signature::Declared;

/// What the module of island values names this code by.
const NAME: &str = "polls";

/// The trait and its two futures, the same on both sides.
fn source() -> String {
    let std = "crate::__rydshift_extern_std";
    let core = "crate::__rydshift_extern_core";
    format!(
        "#[doc(hidden)] pub trait {POLLS} {{ type {POLLED_OUTPUT}; fn polls<__RydshiftWake: Fn() + Send + Sync + 'static>(&mut self, wake: __RydshiftWake) -> {core}::task::Poll<Self::{POLLED_OUTPUT}>; }}\n\
         #[doc(hidden)] pub struct {POLLED}<__RydshiftFuture: ?Sized>(pub {core}::pin::Pin<{std}::boxed::Box<__RydshiftFuture>>);\n\
         #[doc(hidden)] pub struct {AWAITED}<__RydshiftPolling>(pub __RydshiftPolling);\n\
         #[doc(hidden)] pub struct {MAPPED}<__RydshiftFuture: ?Sized, __RydshiftMap>(pub {core}::pin::Pin<{std}::boxed::Box<__RydshiftFuture>>, pub {core}::option::Option<__RydshiftMap>);\n\
         impl<__RydshiftFuture: {core}::future::Future + ?Sized> {POLLS} for {POLLED}<__RydshiftFuture> {{ type {POLLED_OUTPUT} = __RydshiftFuture::Output; fn polls<__RydshiftWake: Fn() + Send + Sync + 'static>(&mut self, wake: __RydshiftWake) -> {core}::task::Poll<__RydshiftFuture::Output> {{ let waker = {std}::task::waker_fn(wake); self.0.as_mut().poll(&mut {core}::task::Context::from_waker(&waker)) }} }}\n\
         impl<__RydshiftPolling> {core}::marker::Unpin for {AWAITED}<__RydshiftPolling> {{}}\n\
         impl<__RydshiftPolling: {POLLS}> {core}::future::Future for {AWAITED}<__RydshiftPolling> {{ type Output = __RydshiftPolling::{POLLED_OUTPUT}; fn poll(self: {core}::pin::Pin<&mut Self>, context: &mut {core}::task::Context<'_>) -> {core}::task::Poll<__RydshiftPolling::{POLLED_OUTPUT}> {{ let waker = context.waker().clone(); self.get_mut().0.polls(move || waker.wake_by_ref()) }} }}\n\
         impl<__RydshiftFuture: ?Sized, __RydshiftMap> {core}::marker::Unpin for {MAPPED}<__RydshiftFuture, __RydshiftMap> {{}}\n\
         impl<__RydshiftFuture: {core}::future::Future + ?Sized, __RydshiftMade, __RydshiftMap: FnOnce(__RydshiftFuture::Output) -> __RydshiftMade> {core}::future::Future for {MAPPED}<__RydshiftFuture, __RydshiftMap> {{ type Output = __RydshiftMade; fn poll(self: {core}::pin::Pin<&mut Self>, context: &mut {core}::task::Context<'_>) -> {core}::task::Poll<__RydshiftMade> {{ let mapped = self.get_mut(); match mapped.0.as_mut().poll(context) {{ {core}::task::Poll::Ready(value) => match mapped.1.take() {{ {core}::option::Option::Some(map) => {core}::task::Poll::Ready(map(value)), {core}::option::Option::None => {core}::unreachable!() }}, {core}::task::Poll::Pending => {core}::task::Poll::Pending }} }} }}"
    )
}

/// The trait, where the crate is analysed with it.
pub(super) fn polls_trait(tcx: TyCtxt<'_>) -> Option<DefId> {
    tcx.hir_crate_items(())
        .free_items()
        .map(|item| item.owner_id.def_id)
        .find(|def| {
            tcx.def_kind(*def) == DefKind::Trait
                && tcx.item_name(def.to_def_id()).as_str() == POLLS
                && is_values_module(tcx, tcx.local_parent(*def))
        })
        .map(LocalDefId::to_def_id)
}

/// The code of the trait, by the name the module of island values knows it by.
pub(super) fn helper() -> (String, Helper) {
    let source = source();
    (
        NAME.to_owned(),
        Helper {
            program: source.clone(),
            island: source,
            features: ["waker_fn".to_owned()].into(),
            home: None,
        },
    )
}

/// Writes a function's type parameters that are futures as what polls them.
pub(super) struct Polling<'tcx> {
    tcx: TyCtxt<'tcx>,
    polls: DefId,
    output: DefId,
    future: DefId,
    future_output: DefId,
    /// The type parameters that are futures the function takes by value.
    pub(super) futures: Vec<Ty<'tcx>>,
}

impl<'tcx> Polling<'tcx> {
    /// Nothing where the crate is not analysed with the trait yet.
    pub(super) fn new(tcx: TyCtxt<'tcx>, declared: &Declared<'tcx>) -> Option<Self> {
        let only = |of: DefId| {
            tcx.associated_items(of)
                .in_definition_order()
                .find(|item| matches!(item.kind, ty::AssocKind::Type { .. }))
                .map(|item| item.def_id)
        };
        let polls = polls_trait(tcx)?;
        let future = future_trait(tcx)?;
        let futures = declared
            .inputs
            .iter()
            .copied()
            .filter(|input| {
                matches!(
                    form(tcx, *input, Way::Taken, &declared.clauses),
                    Some(Form::Future {
                        holder: FutureHolder::Value,
                        ..
                    })
                )
            })
            .collect();
        Some(Polling {
            tcx,
            polls,
            output: only(polls)?,
            future,
            future_output: only(future)?,
            futures,
        })
    }

    /// What `parameter` meets where it polls a future of `output`.
    pub(super) fn bounds(&self, parameter: Ty<'tcx>, output: Ty<'tcx>) -> Vec<ty::Clause<'tcx>> {
        vec![
            ty::TraitRef::new(self.tcx, self.polls, [parameter]).upcast(self.tcx),
            self.gives(parameter, output.into()).upcast(self.tcx),
        ]
    }

    /// That what `parameter` polls gives `term`.
    fn gives(&self, parameter: Ty<'tcx>, term: ty::Term<'tcx>) -> ty::ProjectionClause<'tcx> {
        ty::ProjectionClause {
            projection_term: ty::AliasTerm::new(
                self.tcx,
                ty::AliasTermKind::ProjectionTy {
                    def_id: self.output,
                },
                [parameter],
            ),
            term,
        }
    }

    /// `clause`, a bound of the function's, as its island function states it.
    pub(super) fn clause(&mut self, clause: ty::Clause<'tcx>) -> ty::Clause<'tcx> {
        let clause = clause.fold_with(self);
        let kind = clause.kind();
        match kind.skip_binder() {
            ty::ClauseKind::Trait(predicate)
                if predicate.def_id() == self.future
                    && self.futures.contains(&predicate.self_ty()) =>
            {
                let polls = ty::TraitRef::new(self.tcx, self.polls, [predicate.self_ty()]);
                kind.rebind(polls).upcast(self.tcx)
            }
            ty::ClauseKind::Projection(predicate)
                if predicate.def_id() == self.future_output
                    && self.futures.contains(&predicate.projection_term.self_ty()) =>
            {
                let gives = self.gives(predicate.projection_term.self_ty(), predicate.term);
                kind.rebind(gives).upcast(self.tcx)
            }
            _ => clause,
        }
    }
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Polling<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        match ty.kind() {
            ty::Alias(_, alias)
                if alias.kind.try_to_projection() == Some(self.future_output)
                    && self.futures.contains(&alias.self_ty()) =>
            {
                Ty::new_projection(self.tcx, IsRigid::No, self.output, [alias.self_ty()])
            }
            _ => ty.super_fold_with(self),
        }
    }
}
