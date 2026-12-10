//! A coroutine's type: the future of what it returns, with what it holds that it drops itself.
//!
//! An `async fn` that awaits itself, or another that awaits it, through a box holds a future of
//! its own kind. Rust breaks the cycle at the box, and so does resolving it: where the future is
//! met again within itself, it is the future of what it holds that does not reach it.

use std::cell::{Cell, RefCell};

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, GenericArgsRef, Ty};
use rustc_span::Span;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{Type, Tys};

use super::super::Resolver;

/// The coroutines being resolved, innermost last.
#[derive(Default)]
pub(in crate::resolve) struct Coroutines<'tcx> {
    resolving: RefCell<Vec<Resolving<'tcx>>>,
    /// The lowest place on the stack met again since the type being resolved began, which a type
    /// is cached only above: below it, what it resolved to is what a coroutine is within itself.
    met_below: Cell<Option<usize>>,
}

struct Resolving<'tcx> {
    coroutine: Ty<'tcx>,
    output: Type,
    /// What it is where it is met within itself, once what it holds that does not reach it is
    /// known.
    within: Option<Type>,
    /// How often it was met within itself.
    met: usize,
}

impl<'tcx> Coroutines<'tcx> {
    /// What `coroutine` is if it is being resolved: met within itself.
    fn meet(&self, coroutine: Ty<'tcx>) -> Option<Type> {
        let mut resolving = self.resolving.borrow_mut();
        let (place, entry) = resolving
            .iter_mut()
            .enumerate()
            .rev()
            .find(|(_, entry)| entry.coroutine == coroutine)?;
        entry.met = entry.met.saturating_add(1);
        self.met_below.set(Some(
            self.met_below.get().map_or(place, |met| met.min(place)),
        ));
        Some(
            entry.within.clone().unwrap_or_else(|| {
                Type::Std(StdType::Future, Tys::new(vec![entry.output.clone()]))
            }),
        )
    }

    fn enter(&self, coroutine: Ty<'tcx>, output: Type) -> usize {
        let mut resolving = self.resolving.borrow_mut();
        resolving.push(Resolving {
            coroutine,
            output,
            within: None,
            met: 0,
        });
        resolving.len().saturating_sub(1)
    }

    fn met(&self, place: usize) -> usize {
        self.resolving
            .borrow()
            .get(place)
            .map_or(0, |entry| entry.met)
    }

    fn settle(&self, place: usize, within: Type) {
        if let Some(entry) = self.resolving.borrow_mut().get_mut(place) {
            entry.within = Some(within);
        }
    }

    fn leave(&self, place: usize) {
        self.resolving.borrow_mut().truncate(place);
    }

    /// Starts a type's resolution: what was met before it is handed back to `finish`.
    pub(in crate::resolve) fn begin(&self) -> (Option<usize>, usize) {
        (self.met_below.take(), self.resolving.borrow().len())
    }

    /// Ends a type's resolution begun at `begun`: whether what it resolved to holds wherever the
    /// type is met, and not only within a coroutine being resolved.
    pub(in crate::resolve) fn finish(&self, begun: (Option<usize>, usize)) -> bool {
        let (before, depth) = begun;
        let met = self.met_below.get();
        self.met_below.set(match (before, met) {
            (Some(before), Some(met)) => Some(before.min(met)),
            (before, met) => before.or(met),
        });
        met.is_none_or(|met| met >= depth)
    }
}

impl<'tcx> Resolver<'tcx> {
    /// The future that `coroutine`, of `definition` and `arguments`, is.
    pub(super) fn coroutine_type(
        &self,
        coroutine: Ty<'tcx>,
        definition: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Type {
        let coroutine = self.tcx.erase_and_anonymize_regions(coroutine);
        if let Some(within) = self.coroutines.meet(coroutine) {
            return within;
        }
        let output = self.resolve_type(arguments.as_coroutine().return_ty(), span);
        // What it captured and what it keeps from one suspension to the next is its own to drop,
        // where that has a destructor.
        let typing_env = self.typing_env();
        let captured = arguments.as_coroutine().upvar_tys().iter();
        let kept = self
            .tcx
            .mir_coroutine_witnesses(definition)
            .into_iter()
            .flat_map(|witness| &witness.field_tys)
            .map(|field| {
                ty::EarlyBinder::bind(self.tcx, field.ty)
                    .instantiate(self.tcx, arguments)
                    .skip_normalization()
            });
        let held: Vec<Ty<'tcx>> = captured
            .chain(kept)
            .map(|held| self.tcx.erase_and_anonymize_regions(held))
            .filter(|held| held.needs_drop(self.tcx, typing_env))
            .collect();
        let coroutines = &self.coroutines;
        let place = coroutines.enter(coroutine, output.clone());
        let mut parts = vec![output];
        let mut reaching = Vec::new();
        for held in held {
            let met = coroutines.met(place);
            let resolved = self.resolve_type(held, span);
            if coroutines.met(place) == met {
                push_held(&mut parts, resolved);
            } else {
                reaching.push(held);
            }
        }
        if !reaching.is_empty() {
            coroutines.settle(place, Type::Std(StdType::Future, Tys::new(parts.clone())));
            for held in reaching {
                push_held(&mut parts, self.resolve_type(held, span));
            }
        }
        coroutines.leave(place);
        Type::Std(StdType::Future, Tys::new(parts))
    }
}

/// Adds `held` to a future's `parts`, its output then what it holds, once.
fn push_held(parts: &mut Vec<Type>, held: Type) {
    if !parts.get(1..).unwrap_or_default().contains(&held) {
        parts.push(held);
    }
}
