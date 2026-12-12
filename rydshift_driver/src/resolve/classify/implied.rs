//! What a bound requires in turn: its supertraits, what the impl rustc selects for it asks of the
//! types it is selected for, and its trait of the associated types the impl gives. A body reaches
//! an impl of the crate's through another crate's impl this way, as `io::Error::new`'s
//! `Into<Box<dyn Error>>` reaches the payload's `Error`, and the `Debug` and `Display` that
//! `Error` requires, through the standard library's `From`.

use rustc_data_structures::fx::FxHashSet;
use rustc_middle::ty::{Clause, TraitRef, TypingEnv, Unnormalized, Upcast};
use rustc_type_ir::elaborate::elaborate;

use crate::resolve::Resolver;
use crate::resolve::associated_bounds::Bounded;
use crate::resolve::selection::SelectedImpl;

/// Each bound `root` requires, `root` first, through every impl selected for each, as deep as
/// rustc itself follows obligations.
pub(super) fn implied<'tcx>(
    resolver: &Resolver<'tcx>,
    typing_env: TypingEnv<'tcx>,
    root: TraitRef<'tcx>,
) -> Vec<TraitRef<'tcx>> {
    let tcx = resolver.tcx;
    let limit = tcx.recursion_limit().0;
    let mut found: Vec<TraitRef<'tcx>> = Vec::new();
    let mut seen: FxHashSet<Bounded<'tcx>> = FxHashSet::default();
    let root = Bounded {
        bound: root,
        env: typing_env,
    };
    let mut pending = vec![(root, 0_usize)];
    while let Some((Bounded { bound, env }, depth)) = pending.pop() {
        // A type rustc cannot normalize here is one it has reported, and the bound stands as
        // written.
        let bound = tcx
            .try_normalize_erasing_regions(env, Unnormalized::new_wip(bound))
            .unwrap_or(bound);
        let bounded = Bounded { bound, env }.within(tcx, typing_env);
        if !seen.insert(bounded) {
            continue;
        }
        let Bounded {
            bound: trait_ref,
            env,
        } = bounded;
        found.push(trait_ref);
        if depth >= limit {
            continue;
        }
        let deeper = depth.saturating_add(1);
        let clause: Clause<'tcx> = trait_ref.upcast(tcx);
        let mut required: Vec<TraitRef<'tcx>> = elaborate(tcx, [clause])
            .skip(1)
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref)
            .collect();
        match resolver.select_impl(env, trait_ref) {
            Some(SelectedImpl::Impl { impl_id, arguments }) => {
                required.extend(
                    tcx.clauses_of(impl_id)
                        .instantiate(tcx, arguments)
                        .clauses
                        .into_iter()
                        .filter_map(|clause| clause.skip_normalization().as_trait_clause())
                        .map(|clause| tcx.instantiate_bound_regions_with_erased(clause).trait_ref),
                );
                pending.extend(
                    resolver
                        .associated_bounds(bounded)
                        .into_iter()
                        .map(|required| (required, deeper)),
                );
            }
            Some(SelectedImpl::Builtin { nested }) => required.extend(nested),
            // A bound the body's own parameters prove, or a trait object's, is met by what the
            // caller passes, which records its own.
            Some(SelectedImpl::Enclosing | SelectedImpl::Vtable) | None => {}
        }
        pending.extend(
            required
                .into_iter()
                .map(|bound| (Bounded { bound, env }, deeper)),
        );
    }
    found
}
