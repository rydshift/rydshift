//! Where the standard library's own code calls a closure it is handed, which a `#[track_caller]`
//! closure reports: read from the library's MIR, as rustc reads the location it hands.

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def_id::DefId;
use rustc_middle::mir::{AggregateKind, Rvalue, SourceInfo, StatementKind, TerminatorKind};
use rustc_middle::ty::{
    EarlyBinder, GenericArgsRef, Instance, InstanceKind, ShimKind, Ty, TyKind, TypingEnv,
};
use rydshift_ir::symbol::CallerLocation;

use super::super::Resolver;
use super::super::body::FnTrait;
use super::super::paths::std_key;
use super::each_call::sites_each_call;

/// A function of the library, and the location it was handed where it tracks its caller.
type Reached<'tcx> = (Instance<'tcx>, Option<CallerLocation>);

/// Where the library calls a closure it is handed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::resolve) enum CalledAt {
    Place(CallerLocation),
    /// Where each call says: the runtime hands it the line of each of the library's calls
    /// (`each_call`).
    EachCall,
}

/// What hands the standard library a callable.
#[derive(Clone, Copy)]
pub(super) struct Handing<'tcx> {
    /// The library's function and what it is called at.
    pub function: (DefId, GenericArgsRef<'tcx>),
    /// The callable, or a borrow of it.
    pub operand: Ty<'tcx>,
    /// The function trait the library takes it by, and the tuple of what it hands it.
    pub bound: (FnTrait, Ty<'tcx>),
    /// Where the function is called.
    pub from: CallerLocation,
}

impl<'tcx> Resolver<'tcx> {
    /// Where what `handing` hands `closure` calls it; `None` where that is no one place.
    pub(super) fn library_call_of(
        &self,
        closure: Ty<'tcx>,
        handing: Handing<'tcx>,
        typing_env: TypingEnv<'tcx>,
    ) -> Option<CalledAt> {
        let tcx = self.tcx;
        let borrowed = handing.operand.is_ref();
        let (function, arguments) = handing.function;
        if !borrowed
            && let Some(receiver) = arguments.types().next()
            && sites_each_call(tcx, &std_key(tcx, function), receiver)
        {
            return Some(CalledAt::EachCall);
        }
        let places = self.library_places(closure, handing.function, handing.from, typing_env);
        if let [place] = places.as_slice() {
            return Some(CalledAt::Place(*place));
        }
        if !places.is_empty() || !borrowed {
            return None;
        }
        // What the function makes calls a borrow later, whose own impl calls the closure.
        let (through, taken) = handing.bound;
        let lang = tcx.lang_items();
        let trait_def = match through {
            FnTrait::Fn => lang.fn_trait(),
            FnTrait::FnMut => lang.fn_mut_trait(),
            FnTrait::FnOnce => lang.fn_once_trait(),
        }?;
        let method = tcx
            .associated_items(trait_def)
            .in_definition_order()
            .find(|item| item.is_fn())?
            .def_id;
        let arguments = tcx.mk_args(&[handing.operand.into(), taken.into()]);
        match self
            .library_places(closure, (method, arguments), handing.from, typing_env)
            .as_slice()
        {
            [place] => Some(CalledAt::Place(*place)),
            [] | [_, _, ..] => None,
        }
    }

    /// The places the call of the standard library's `def_id` at `generic_args`, made at `from`,
    /// calls `closure` from before it returns.
    pub(super) fn library_places(
        &self,
        closure: Ty<'tcx>,
        (def_id, generic_args): (DefId, GenericArgsRef<'tcx>),
        from: CallerLocation,
        typing_env: TypingEnv<'tcx>,
    ) -> Vec<CallerLocation> {
        self.library_calls_of(
            closure,
            (def_id, generic_args),
            from,
            typing_env,
            &|called| {
                self.tcx
                    .trait_of_assoc(called)
                    .is_some_and(|trait_id| self.fn_trait(trait_id).is_some())
            },
        )
    }

    /// The places the call of the standard library's `def_id` at `generic_args`, made at `from`,
    /// calls a method `is` names of `receiver` from before it returns.
    pub(super) fn library_calls_of(
        &self,
        receiver: Ty<'tcx>,
        (def_id, generic_args): (DefId, GenericArgsRef<'tcx>),
        from: CallerLocation,
        typing_env: TypingEnv<'tcx>,
        is: &dyn Fn(DefId) -> bool,
    ) -> Vec<CallerLocation> {
        let tcx = self.tcx;
        let receiver = tcx.erase_and_anonymize_regions(receiver);
        let mut places: Vec<CallerLocation> = Vec::new();
        let mut seen: FxHashSet<Instance<'tcx>> = FxHashSet::default();
        let mut pending: Vec<Reached<'tcx>> = self
            .library_instance(def_id, generic_args, from, typing_env)
            .into_iter()
            .collect();
        while let Some((instance, handed)) = pending.pop() {
            if !seen.insert(instance) {
                continue;
            }
            let body = tcx.instance_mir(instance.def);
            let written = |ty: Ty<'tcx>| {
                instance.instantiate_mir_and_normalize_erasing_regions(
                    tcx,
                    typing_env,
                    EarlyBinder::bind(tcx, ty),
                )
            };
            for block in body.basic_blocks.iter() {
                // A closure of the library's own that holds it may be called through a `dyn`.
                for statement in &block.statements {
                    if let StatementKind::Assign(assigned) = &statement.kind
                        && let Rvalue::Aggregate(kind, _) = &assigned.1
                        && let AggregateKind::Closure(made, arguments) = **kind
                        && let TyKind::Closure(_, arguments) =
                            written(Ty::new_closure(tcx, made, arguments)).kind()
                        && holds(arguments, receiver)
                    {
                        pending.push((Instance::new_raw(made, arguments), None));
                    }
                }
                let Some(terminator) = &block.terminator else {
                    continue;
                };
                let TerminatorKind::Call { func, fn_span, .. } = &terminator.kind else {
                    continue;
                };
                let TyKind::FnDef(called, arguments) = written(func.ty(body, tcx)).kind() else {
                    continue;
                };
                let arguments = arguments.skip_binder();
                if !holds(arguments, receiver) {
                    continue;
                }
                let place = body.caller_location_span(
                    SourceInfo {
                        span: *fn_span,
                        ..terminator.source_info
                    },
                    handed,
                    tcx,
                    |span| CallerLocation::At(self.caller_location(span)),
                );
                if is(*called) && arguments.type_at(0) == receiver {
                    if !places.contains(&place) {
                        places.push(place);
                    }
                } else {
                    pending.extend(self.library_instance(*called, arguments, place, typing_env));
                }
            }
        }
        places
    }

    /// The function `def_id` at `generic_args` is, called at `place`, where its body is known.
    fn library_instance(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        place: CallerLocation,
        typing_env: TypingEnv<'tcx>,
    ) -> Option<Reached<'tcx>> {
        let tcx = self.tcx;
        let generic_args = tcx.erase_and_anonymize_regions(generic_args);
        // An error was reported where the program's own call was checked.
        let instance = Instance::try_resolve(tcx, typing_env, def_id, generic_args)
            .ok()
            .flatten()?;
        let known = match instance.def {
            InstanceKind::Item(item) => tcx.is_mir_available(item),
            InstanceKind::Shim(ShimKind::ClosureOnce { .. }) => true,
            InstanceKind::Shim(_)
            | InstanceKind::Intrinsic(_)
            | InstanceKind::LlvmIntrinsic(_)
            | InstanceKind::Virtual(..) => false,
        };
        known.then(|| {
            let tracks = instance.def.requires_caller_location(tcx);
            (instance, tracks.then_some(place))
        })
    }
}

/// Whether `arguments` name `closure`.
pub(super) fn holds<'tcx>(arguments: GenericArgsRef<'tcx>, closure: Ty<'tcx>) -> bool {
    arguments
        .types()
        .any(|ty| ty.walk().any(|part| part.as_type() == Some(closure)))
}
