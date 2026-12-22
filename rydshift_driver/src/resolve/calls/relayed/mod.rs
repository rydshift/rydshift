//! A `#[track_caller]` closure the program's generic code is handed. Where the standard library
//! calls one that code hands on is found by what the crate calls the code with, as generic code
//! alone does not say which of its callables tracks its caller; and a borrow of one reports the
//! line of the borrow's own impl that calls it, whoever calls the borrow. Another crate's generic
//! code hands each callable of a type parameter the line it is called from itself, which only a
//! library's call from no one line is beyond.

use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    EarlyBinder, GenericArgs, GenericArgsRef, Instance, InstanceKind, Ty, TyKind, TypingEnv,
    Unnormalized,
};
use rustc_span::{Span, sym};
use rydshift_ir::symbol::CallerLocation;

use crate::resolve::Resolver;
use crate::resolve::body::FnTrait;
use crate::resolve::calls::library_sites::{CalledAt, Handing, holds};

mod bodies;

use bodies::{MirCall, calls, closures_made};

/// Where the closures that track their callers are called, by the calls that hand them on.
#[derive(Default)]
pub(in crate::resolve) struct Relayed {
    /// Where the operand at this position of the call at this span is called: one generic code
    /// hands the standard library, or a borrow of a closure handed to generic code.
    places: FxHashMap<(Span, usize), CalledAt>,
    /// The calls that hand generic code a closure that cannot be told where it is called: from
    /// several places, or after the call of the library that takes it.
    refused: FxHashSet<Span>,
}

/// A call of a body generic code's closure reaches, at what it reaches it with.
struct Reached<'body, 'tcx> {
    /// The function whose body makes the call.
    within: Instance<'tcx>,
    call: &'body MirCall<'tcx>,
    operands: &'body [Ty<'tcx>],
    def_id: DefId,
    arguments: GenericArgsRef<'tcx>,
    /// The program's function it calls, where it does.
    next: Option<Instance<'tcx>>,
}

impl<'tcx> Resolver<'tcx> {
    /// Where the operand at `position` of the call at `fn_span` is called, where it is a closure
    /// that tracks its caller, or may stand for one, and is told so.
    pub(super) fn relayed_place(&self, fn_span: Span, position: usize) -> Option<CalledAt> {
        self.relayed().places.get(&(fn_span, position)).copied()
    }

    /// Reports the call at `span`, whose function is named at `fn_span`, where generic code cannot
    /// tell the closure it is handed where it is called.
    pub(super) fn refuse_relayed(&self, fn_span: Span, span: Span) {
        if self.relayed().refused.contains(&fn_span) {
            self.error(
                span,
                "rydshift: the standard library calls this `#[track_caller]` closure from no one place",
            );
        }
    }

    fn relayed(&self) -> &Relayed {
        self.relayed.get_or_init(|| {
            let mut relayed = Relayed::default();
            if self.enables(sym::closure_track_caller) {
                for owner in self.tcx.mir_keys(()) {
                    let owner = owner.to_def_id();
                    if matches!(
                        self.tcx.def_kind(owner),
                        DefKind::Fn | DefKind::AssocFn | DefKind::Closure
                    ) && self.tcx.is_mir_available(owner)
                    {
                        self.relay_calls_of(owner, &mut relayed);
                    }
                }
            }
            relayed
        })
    }

    /// Follows each tracked closure `owner` hands the program's generic code.
    fn relay_calls_of(&self, owner: DefId, relayed: &mut Relayed) {
        let tcx = self.tcx;
        let typing_env = TypingEnv::post_analysis(tcx, owner);
        let normalized = |ty: Ty<'tcx>| {
            tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(ty))
                .unwrap_or(ty)
        };
        let within = Instance::new_raw(owner, GenericArgs::identity_for_item(tcx, owner));
        for call in calls(tcx.instance_mir(InstanceKind::Item(owner)), tcx) {
            let called = normalized(call.called);
            let TyKind::FnDef(def_id, arguments) = called.kind() else {
                continue;
            };
            let arguments = arguments.skip_binder();
            let Some(next) = self.program_instance(*def_id, arguments, typing_env) else {
                continue;
            };
            let mut tracked: Vec<Ty<'tcx>> = Vec::new();
            for part in arguments.types().flat_map(|ty| ty.walk()) {
                if let Some(ty) = part.as_type()
                    && matches!(ty.kind(), TyKind::Closure(definition, _) | TyKind::CoroutineClosure(definition, _) if self.tracks(*definition))
                    && !tracked.contains(&ty)
                {
                    tracked.push(ty);
                }
            }
            let operands: Vec<Ty<'tcx>> = call
                .operands
                .iter()
                .map(|operand| normalized(*operand))
                .collect();
            for closure in tracked {
                let reached = Reached {
                    within,
                    call: &call,
                    operands: &operands,
                    def_id: *def_id,
                    arguments,
                    next: Some(next),
                };
                let refused = !self.lend(closure, &reached, typing_env, relayed)
                    && self.relay(closure, next, typing_env, relayed);
                if refused {
                    relayed.refused.insert(call.fn_span);
                }
            }
        }
    }

    /// Finds where the standard library calls `closure`, which `first` and what it calls hand it.
    /// Whether that is from no one place.
    fn relay(
        &self,
        closure: Ty<'tcx>,
        first: Instance<'tcx>,
        typing_env: TypingEnv<'tcx>,
        relayed: &mut Relayed,
    ) -> bool {
        let mut refused = false;
        self.reach(closure, first, typing_env, &mut |reached| {
            if reached.next.is_some() {
                return !self.lend(closure, reached, typing_env, relayed);
            }
            for (position, place) in self.handed_places(closure, reached, typing_env) {
                let key = (reached.call.fn_span, position);
                let known = relayed.places.get(&key).copied();
                match place {
                    // Another crate's generic code hands the closure that line itself.
                    Some(_) if !reached.within.def_id().is_local() => {}
                    Some(place) if known.is_none_or(|known| known == place) => {
                        relayed.places.insert(key, place);
                    }
                    Some(_) | None => refused = true,
                }
            }
            false
        });
        refused
    }

    /// Where the call `reached` hands generic code, as a callable, a borrow of `closure`, or the
    /// closure itself where that code is another crate's, which is translated without knowing of
    /// it, finds the one place it is called from. Whether it hands one.
    fn lend(
        &self,
        closure: Ty<'tcx>,
        reached: &Reached<'_, 'tcx>,
        typing_env: TypingEnv<'tcx>,
        relayed: &mut Relayed,
    ) -> bool {
        let Some(next) = reached.next else {
            return false;
        };
        let elsewhere = !next.def_id().is_local();
        let lent: Vec<usize> = reached
            .operands
            .iter()
            .enumerate()
            .filter(|(_, operand)| {
                (operand.is_ref() || elsewhere)
                    && operand.peel_refs() == closure
                    && self
                        .callable_bound(reached.def_id, reached.arguments, **operand, typing_env)
                        .is_some()
            })
            .map(|(position, _)| position)
            .collect();
        if lent.is_empty() {
            return false;
        }
        let mut places: Vec<Option<CalledAt>> = Vec::new();
        let mut handed_on = false;
        let mut unplaced = false;
        self.reach(closure, next, typing_env, &mut |inner| {
            // A call of the closure itself reaches its body, which hands it to nothing.
            let called = self.called_place(closure, inner, typing_env);
            if called.is_none() && inner.next.is_some() {
                return true;
            }
            let handed = self.handed_places(closure, inner, typing_env);
            // Another crate's generic code hands the closure the line of each of its own calls,
            // and of each of the library's that calls it from one.
            if !inner.within.def_id().is_local() {
                unplaced |= handed.iter().any(|(_, place)| place.is_none());
                return false;
            }
            handed_on |= !handed.is_empty();
            for place in called
                .into_iter()
                .chain(handed.into_iter().map(|(_, place)| place))
                .map(|place| self.seen_from(reached, inner, place?))
            {
                if !places.contains(&place) {
                    places.push(place);
                }
            }
            false
        });
        let fn_span = reached.call.fn_span;
        if unplaced {
            relayed.refused.insert(fn_span);
            return true;
        }
        // Another crate's code calls a borrow through whichever function trait it names, and the
        // borrow reports the line of its own impl of that trait.
        if elsewhere {
            for position in &lent {
                if let Some(TyKind::Ref(_, _, mutability)) = reached
                    .operands
                    .get(*position)
                    .map(|operand| operand.kind())
                {
                    let shared = !mutability.is_mut();
                    relayed.places.insert(
                        (fn_span, *position),
                        CalledAt::Place(CallerLocation::Forwarded { shared }),
                    );
                }
            }
            return true;
        }
        // Generic code that only calls a closure says where itself.
        let by_value = lent
            .iter()
            .all(|position| reached.operands.get(*position) == Some(&closure));
        if by_value && !handed_on {
            return true;
        }
        match places.as_slice() {
            // Nothing calls it.
            [] => {}
            [Some(place)]
                if lent.iter().all(|position| {
                    relayed
                        .places
                        .get(&(fn_span, *position))
                        .is_none_or(|known| known == place)
                }) =>
            {
                relayed
                    .places
                    .extend(lent.iter().map(|position| ((fn_span, *position), *place)));
            }
            [Some(_) | None] | [_, _, ..] => {
                relayed.refused.insert(fn_span);
            }
        }
        true
    }

    /// `place`, where `inner` calls a closure the call `reached` hands it, as the function that
    /// makes `reached` names it: the caller `inner`'s function inherits is that call, where it is
    /// the function called, and is not known where another calls it.
    fn seen_from(
        &self,
        reached: &Reached<'_, 'tcx>,
        inner: &Reached<'_, 'tcx>,
        place: CalledAt,
    ) -> Option<CalledAt> {
        match place {
            CalledAt::Place(CallerLocation::Inherited) => (reached.next == Some(inner.within))
                .then(|| CalledAt::Place(self.called_from(reached))),
            CalledAt::Place(
                CallerLocation::At(_)
                | CallerLocation::Handed
                | CallerLocation::Forwarded { .. }
                | CallerLocation::Std(_)
                | CallerLocation::Unlocated { .. },
            )
            | CalledAt::EachCall => Some(place),
        }
    }

    /// Where a call through a function trait that `reached` makes of `closure`, or of a borrow of
    /// it, calls the closure: there, or in the borrow's own impl.
    fn called_place(
        &self,
        closure: Ty<'tcx>,
        reached: &Reached<'_, 'tcx>,
        typing_env: TypingEnv<'tcx>,
    ) -> Option<Option<CalledAt>> {
        let trait_id = self.tcx.trait_of_assoc(reached.def_id)?;
        self.fn_trait(trait_id)?;
        let called = reached.arguments.type_at(0);
        (called.peel_refs() == closure).then(|| {
            let from = self.called_from(reached);
            if called == closure {
                return Some(CalledAt::Place(from));
            }
            let function = (reached.def_id, reached.arguments);
            match self
                .library_places(closure, function, from, typing_env)
                .as_slice()
            {
                [place] => Some(CalledAt::Place(*place)),
                [] | [_, _, ..] => None,
            }
        })
    }

    /// Where the standard library calls each operand of `reached` that is `closure` or a borrow of
    /// it and that it takes as a callable.
    fn handed_places(
        &self,
        closure: Ty<'tcx>,
        reached: &Reached<'_, 'tcx>,
        typing_env: TypingEnv<'tcx>,
    ) -> Vec<(usize, Option<CalledAt>)> {
        if self.is_user(reached.def_id) {
            return Vec::new();
        }
        reached
            .operands
            .iter()
            .enumerate()
            .filter(|(_, operand)| operand.peel_refs() == closure)
            .filter_map(|(position, operand)| {
                let bound =
                    self.callable_bound(reached.def_id, reached.arguments, *operand, typing_env)?;
                let handing = Handing {
                    function: (reached.def_id, reached.arguments),
                    operand: *operand,
                    bound,
                    from: self.called_from(reached),
                };
                Some((position, self.library_call_of(closure, handing, typing_env)))
            })
            .collect()
    }

    fn called_from(&self, reached: &Reached<'_, 'tcx>) -> CallerLocation {
        if self.tracks(reached.within.def_id()) {
            CallerLocation::Inherited
        } else {
            CallerLocation::At(self.caller_location(reached.call.fn_span))
        }
    }

    /// Visits each call, of `first` and of the program's functions `visit` says to follow a call
    /// into, that is of something that holds `closure`.
    fn reach(
        &self,
        closure: Ty<'tcx>,
        first: Instance<'tcx>,
        typing_env: TypingEnv<'tcx>,
        visit: &mut dyn FnMut(&Reached<'_, 'tcx>) -> bool,
    ) {
        let tcx = self.tcx;
        let mut seen: FxHashSet<Instance<'tcx>> = FxHashSet::default();
        let mut pending = vec![first];
        while let Some(within) = pending.pop() {
            if !seen.insert(within) {
                continue;
            }
            let body = tcx.instance_mir(within.def);
            let written = |ty: Ty<'tcx>| {
                within.instantiate_mir_and_normalize_erasing_regions(
                    tcx,
                    typing_env,
                    EarlyBinder::bind(tcx, ty),
                )
            };
            pending.extend(closures_made(body).filter_map(|(made, arguments)| {
                let made = written(Ty::new_closure(tcx, made, arguments));
                match made.kind() {
                    TyKind::Closure(made, arguments) if holds(arguments, closure) => {
                        Some(Instance::new_raw(*made, arguments))
                    }
                    _ => None,
                }
            }));
            for call in calls(body, tcx) {
                let called = written(call.called);
                let TyKind::FnDef(def_id, arguments) = called.kind() else {
                    continue;
                };
                let arguments = arguments.skip_binder();
                if !holds(arguments, closure) {
                    continue;
                }
                let operands: Vec<Ty<'tcx>> = call
                    .operands
                    .iter()
                    .map(|operand| written(*operand))
                    .collect();
                let reached = Reached {
                    within,
                    call: &call,
                    operands: &operands,
                    def_id: *def_id,
                    arguments,
                    next: self.program_instance(*def_id, arguments, typing_env),
                };
                if visit(&reached) {
                    pending.extend(reached.next);
                }
            }
        }
    }

    /// The function of the program's that `def_id` at `arguments` is.
    fn program_instance(
        &self,
        def_id: DefId,
        arguments: GenericArgsRef<'tcx>,
        typing_env: TypingEnv<'tcx>,
    ) -> Option<Instance<'tcx>> {
        let arguments = self.tcx.erase_and_anonymize_regions(arguments);
        // An error was reported where the program's own call was checked.
        let instance = Instance::try_resolve(self.tcx, typing_env, def_id, arguments)
            .ok()
            .flatten()?;
        match instance.def {
            InstanceKind::Item(item) if self.is_user(item) && self.tcx.is_mir_available(item) => {
                Some(instance)
            }
            InstanceKind::Item(_)
            | InstanceKind::Shim(_)
            | InstanceKind::Intrinsic(_)
            | InstanceKind::LlvmIntrinsic(_)
            | InstanceKind::Virtual(..) => None,
        }
    }

    /// The function trait a bound of `def_id` at `arguments` takes a value of type `operand` by,
    /// and the tuple of what it hands it.
    pub(super) fn callable_bound(
        &self,
        def_id: DefId,
        arguments: GenericArgsRef<'tcx>,
        operand: Ty<'tcx>,
        typing_env: TypingEnv<'tcx>,
    ) -> Option<(FnTrait, Ty<'tcx>)> {
        let tcx = self.tcx;
        self.clauses(def_id, arguments)
            .into_iter()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .find_map(|bound| {
                let through = self.fn_trait(bound.def_id)?;
                let normalized = |ty| {
                    tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(ty))
                        .ok()
                };
                (normalized(bound.self_ty())? == operand)
                    .then(|| normalized(bound.args.type_at(1)))
                    .flatten()
                    .map(|taken| (through, taken))
            })
    }
}
