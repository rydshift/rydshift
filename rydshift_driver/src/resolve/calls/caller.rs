//! Which calls hand their callee the caller's location, as a `#[track_caller]` callee takes it.

use rustc_attr_ir::LangItem;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, Instance, TyKind};
use rustc_span::Span;
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};

use super::super::body::{BodyResolver, FnTrait};
use super::super::paths::std_key;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(in crate::resolve) fn call_caller(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<rydshift_ir::symbol::CallerLocation> {
        if self.resolver.tcx.is_lang_item(def_id, LangItem::FuturePoll) {
            return Some(self.poll_caller(generic_args, span));
        }
        self.requires_caller(def_id, generic_args)
            .then(|| self.caller(span))
    }

    /// What a poll hands the future it reaches, which an async body that tracks its caller
    /// reports: the line of `Pin<P>`'s `poll` where it goes through a pin, and its own location
    /// where it polls the future itself.
    fn poll_caller(&self, generic_args: GenericArgsRef<'tcx>, span: Span) -> CallerLocation {
        let polled = generic_args
            .types()
            .next()
            .map(|polled| self.ty(polled, span));
        if polled.is_some_and(|polled| polled.polled_through_pin()) {
            CallerLocation::Std(StdPanicSite::Library(LibrarySite::FuturePinPoll))
        } else {
            self.caller(span)
        }
    }

    /// Where `def_id` as the value `id` reports a panic, where it tracks its caller: the method of
    /// the `Fn` trait a bound calls it through, its definition as a function pointer, and nothing
    /// Rust's location can be told of otherwise.
    pub(in crate::resolve) fn value_caller(
        &self,
        id: ExprId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<CallerLocation> {
        if !self.requires_caller(def_id, generic_args) {
            return None;
        }
        let id = self.strip_scopes(id);
        let site = |site| CallerLocation::Std(StdPanicSite::Library(site));
        Some(match self.called_through.get(&id) {
            Some(FnTrait::Fn) => site(LibrarySite::FnCall),
            Some(FnTrait::FnMut) => site(LibrarySite::FnMutCallMut),
            Some(FnTrait::FnOnce) => site(LibrarySite::FnOnceCallOnce),
            None if self.reified_pointers.contains(&id) => CallerLocation::At(
                self.resolver
                    .caller_location(self.resolver.tcx.def_span(def_id)),
            ),
            None => CallerLocation::Unlocated,
        })
    }

    /// Notes each of `args` that the callee `def_id` takes as a type parameter bounded by a trait
    /// of the `Fn` family, by the trait a call of it goes through: the first of `Fn`, `FnMut` and
    /// `FnOnce` the bounds name, as Rust's call operator chooses.
    pub(in crate::resolve) fn note_called_through(&mut self, def_id: DefId, args: &[ExprId]) {
        let tcx = self.resolver.tcx;
        if !matches!(tcx.def_kind(def_id), DefKind::Fn | DefKind::AssocFn) {
            return;
        }
        let identity = GenericArgs::identity_for_item(tcx, def_id);
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def_id)
                .instantiate(tcx, identity)
                .skip_normalization(),
        );
        let clauses = self.resolver.clauses(def_id, identity);
        let lang = tcx.lang_items();
        for (input, argument) in signature.inputs().iter().zip(args) {
            if !matches!(input.kind(), TyKind::Param(_)) {
                continue;
            }
            let bounded = |trait_id: Option<DefId>| {
                clauses
                    .iter()
                    .filter_map(|clause| clause.as_trait_clause())
                    .any(|clause| {
                        let predicate = clause.skip_binder();
                        Some(predicate.def_id()) == trait_id && predicate.self_ty() == *input
                    })
            };
            let through = if bounded(lang.fn_trait()) {
                FnTrait::Fn
            } else if bounded(lang.fn_mut_trait()) {
                FnTrait::FnMut
            } else if bounded(lang.fn_once_trait()) {
                FnTrait::FnOnce
            } else {
                continue;
            };
            let value = self.strip_scopes(*argument);
            self.called_through.insert(value, through);
        }
    }

    pub(in crate::resolve) fn requires_caller(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> bool {
        // A method whose requirement takes the location is handed it whichever impl is chosen,
        // as the standard library's tracked traits are: an impl that does not track ignores it.
        if trait_call_may_track(&std_key(self.resolver.tcx, def_id))
            || (self.resolver.tcx.trait_of_assoc(def_id).is_some()
                && self.resolver.requirement_caller(def_id).handed())
        {
            return true;
        }
        let instance =
            Instance::try_resolve(self.resolver.tcx, self.typing_env, def_id, generic_args)
                .ok()
                .flatten();
        instance.map_or_else(
            || self.resolver.tracks(def_id),
            |instance| instance.def.requires_caller_location(self.resolver.tcx),
        )
    }
}

/// A trait method with a tracked standard-library impl. Its caller is handed through the
/// witness even when the selected impl is not known until monomorphization.
fn trait_call_may_track(path: &str) -> bool {
    match OpsFunction::parse(path) {
        Some(
            OpsFunction::Binary(
                BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::Rem
                | BinaryOp::Shl
                | BinaryOp::Shr
                | BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge,
            )
            | OpsFunction::Assign(
                BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::Rem
                | BinaryOp::Shl
                | BinaryOp::Shr,
            )
            | OpsFunction::Unary(UnaryOp::Neg)
            | OpsFunction::Index
            | OpsFunction::IndexMut,
        ) => return true,
        Some(
            OpsFunction::Binary(BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor)
            | OpsFunction::Assign(
                BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge,
            )
            | OpsFunction::Unary(UnaryOp::Not)
            | OpsFunction::DerefMut
            | OpsFunction::AsRef,
        )
        | None => {}
    }
    if matches!(
        CloneFunction::parse(path),
        Some(CloneFunction::Clone | CloneFunction::CloneFrom)
    ) {
        return true;
    }
    matches!(
        CmpFunction::parse(path),
        Some(
            CmpFunction::Clamp
                | CmpFunction::PartialEq
                | CmpFunction::PartialLt
                | CmpFunction::PartialLe
                | CmpFunction::PartialGt
                | CmpFunction::PartialGe
                | CmpFunction::PartialCmp
        )
    )
}
