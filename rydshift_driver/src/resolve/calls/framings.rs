//! What a call hands, while it runs, the methods of the program's impls of another crate's traits
//! that the code it calls reaches and that key a value by one of their own type parameters, which
//! that code's own calls of the method hand none of (`rydshift_ir::body::Framing`). Which methods
//! a call reaches, and at which arguments, is rustc's: the items its instance uses, to the first
//! of the crate's own.

use std::rc::Rc;

use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::mono::{CollectionMode, MonoItem};
use rustc_middle::ty::{
    EarlyBinder, GenericArgKind, GenericArgsRef, GenericParamDefKind, Instance, InstanceKind, Ty,
    TypeVisitableExt, TypingEnv,
};
use rustc_span::Span;
use rydshift_ir::body::Framing;
use rydshift_ir::symbol::SpanId;

use super::super::Resolver;
use super::super::body::BodyResolver;

/// A method of the crate's that a call reaches, with the types of its own type parameters.
type Reached<'tcx> = (DefId, Vec<Ty<'tcx>>);

/// The instance a method is reached under, where what reaches it is generic, and the types the
/// method's own type parameters are at there.
type FramedArguments<'tcx> = (Option<GenericArgsRef<'tcx>>, Vec<Ty<'tcx>>);

impl<'tcx> Resolver<'tcx> {
    /// Whether `function` is a method of the crate's impl of another crate's trait with type
    /// parameters of its own, which that crate's calls of the method choose.
    fn framed_candidate(&self, function: DefId) -> bool {
        let tcx = self.tcx;
        function.is_local()
            && tcx.def_kind(function) == DefKind::AssocFn
            && tcx
                .impl_of_assoc(function)
                .and_then(|implementation| tcx.impl_opt_trait_ref(implementation))
                .is_some_and(|trait_ref| !trait_ref.skip_binder().def_id.is_local())
            && tcx
                .generics_of(function)
                .own_params
                .iter()
                .any(|param| matches!(param.kind, GenericParamDefKind::Type { .. }))
    }

    /// The crate's methods `instance` reaches through code of other crates, with the types of
    /// their own type parameters; `instance` itself where it is one.
    fn reached_members(&self, instance: Instance<'tcx>) -> Rc<Vec<Reached<'tcx>>> {
        if let Some(reached) = self.caches.framed_reached.borrow().get(&instance) {
            return Rc::clone(reached);
        }
        let tcx = self.tcx;
        let mut reached: Vec<Reached<'tcx>> = Vec::new();
        let mut seen: FxHashSet<Instance<'tcx>> = FxHashSet::default();
        let mut pending = vec![instance];
        while let Some(next) = pending.pop() {
            if !seen.insert(next) {
                continue;
            }
            let def = next.def_id();
            if def.is_local() {
                // The crate's own code hands what it calls at its own calls.
                if self.framed_candidate(def) {
                    let parent = tcx.generics_of(def).parent_count;
                    let own: Vec<Ty<'tcx>> = next
                        .args
                        .iter()
                        .skip(parent)
                        .filter_map(|argument| match argument.kind() {
                            GenericArgKind::Type(ty) => Some(ty),
                            GenericArgKind::Lifetime(_) | GenericArgKind::Const(_) => None,
                        })
                        .collect();
                    if !reached.contains(&(def, own.clone())) {
                        reached.push((def, own));
                    }
                }
                continue;
            }
            // As rustc's collector, code another crate builds of its own, and a call through a
            // vtable or of an intrinsic, has no items this crate lists.
            let listed = match next.def {
                InstanceKind::Item(item) => tcx.is_mir_available(item),
                InstanceKind::Virtual(..) | InstanceKind::Intrinsic(_) => false,
                _ => true,
            };
            if !listed {
                continue;
            }
            // What rustc could not list of an instance is listed by no code that runs.
            let Ok((used, _)) = tcx.items_of_instance((next, CollectionMode::UsedItems)) else {
                continue;
            };
            for item in used {
                if let MonoItem::Fn(called) = item.node {
                    pending.push(called);
                }
            }
        }
        let reached = Rc::new(reached);
        self.caches
            .framed_reached
            .borrow_mut()
            .insert(instance, Rc::clone(&reached));
        reached
    }

    /// The methods a call of `callee` at `arguments`, written in `root` at `root_arguments`,
    /// reaches; none where rustc resolves no instance of it.
    fn call_reaches(
        &self,
        (callee, arguments): (DefId, GenericArgsRef<'tcx>),
        root_arguments: Option<GenericArgsRef<'tcx>>,
    ) -> Rc<Vec<Reached<'tcx>>> {
        let tcx = self.tcx;
        let arguments = match root_arguments {
            Some(root) => EarlyBinder::bind(tcx, arguments)
                .instantiate(tcx, root)
                .skip_normalization(),
            None => arguments,
        };
        let arguments = tcx.erase_and_anonymize_regions(arguments);
        if arguments.has_param() {
            return Rc::new(Vec::new());
        }
        match Instance::try_resolve(tcx, TypingEnv::fully_monomorphized(), callee, arguments) {
            Ok(Some(instance)) => self.reached_members(instance),
            Ok(None) | Err(_) => Rc::new(Vec::new()),
        }
    }
}

impl<'tcx> Resolver<'tcx> {
    /// The types, written in `root`, that give the own type parameters a method is reached at in
    /// every instance of `root` in `at`: the types themselves where every instance reaches it at
    /// the same, and otherwise, for each, a type the call's `arguments` hold, or a parameter of
    /// `root`, that each instance makes the one it reaches it at; none where no such type does.
    fn framed_types(
        &self,
        root: DefId,
        arguments: GenericArgsRef<'tcx>,
        at: &[(Option<GenericArgsRef<'tcx>>, Vec<Ty<'tcx>>)],
    ) -> Vec<Option<Ty<'tcx>>> {
        let tcx = self.tcx;
        let Some((_, first)) = at.first() else {
            return Vec::new();
        };
        if at.iter().all(|(_, own)| own == first) {
            return first.iter().copied().map(Some).collect();
        }
        let candidates: Vec<Ty<'tcx>> = arguments
            .iter()
            .flat_map(|argument| argument.walk())
            .filter_map(|part| part.as_type())
            .chain(
                rustc_middle::ty::GenericArgs::identity_for_item(tcx, root)
                    .iter()
                    .filter_map(|part| part.as_type()),
            )
            .collect();
        (0..first.len())
            .map(|position| {
                candidates.iter().copied().find(|candidate| {
                    at.iter().all(|(root_arguments, own)| {
                        let made = match root_arguments {
                            Some(root_arguments) => EarlyBinder::bind(tcx, *candidate)
                                .instantiate(tcx, root_arguments)
                                .skip_normalization(),
                            None => *candidate,
                        };
                        own.get(position) == Some(&tcx.erase_and_anonymize_regions(made))
                    })
                })
            })
            .collect()
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Records what the call at `span`, written as the call of span id `called`, of `callee` at
    /// `arguments` hands the methods it reaches while it runs: where it is written in generic
    /// code, what every instance of that code reaches, each method at the one set of types every
    /// instance reaches it at.
    pub(super) fn note_framings(
        &mut self,
        (span, called): (Span, SpanId),
        callee: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) {
        let tcx = self.resolver.tcx;
        let root = tcx.typeck_root_def_id(self.owner);
        let generic = tcx.generics_of(root).requires_monomorphization(tcx);
        let mut reached: FxHashMap<DefId, Vec<FramedArguments<'tcx>>> = FxHashMap::default();
        let instances = if generic {
            self.resolver
                .root_instances(root)
                .into_iter()
                .map(Some)
                .collect()
        } else {
            vec![None]
        };
        for root_arguments in instances {
            for (member, own) in self
                .resolver
                .call_reaches((callee, arguments), root_arguments)
                .iter()
            {
                reached
                    .entry(*member)
                    .or_default()
                    .push((root_arguments, own.clone()));
            }
        }
        let mut members: Vec<_> = reached.into_iter().collect();
        members.sort_by_key(|(member, _)| tcx.def_path_hash(*member));
        for (member, at) in members {
            let Some(symbol) = self.resolver.symbol_of(member) else {
                continue;
            };
            // A parameter no type of the code gives is handed as a layout that fails where it
            // is read, which only a method that reads it does.
            let own = self.resolver.framed_types(root, arguments, &at);
            let absent: Vec<usize> = own
                .iter()
                .enumerate()
                .filter(|(_, ty)| ty.is_none())
                .map(|(position, _)| position)
                .collect();
            let own = own
                .into_iter()
                .map(|ty| ty.unwrap_or(tcx.types.unit))
                .collect();
            let site = self.resolver.framing_site(self.owner, span, own);
            self.framings.push(Framing {
                span: called,
                member: symbol,
                site,
                absent,
            });
        }
    }
}
