//! What the values the island keeps may borrow of a function's parameters lent as bytes, which
//! the export keeps for as long as those values live: what it holds is otherwise gone once the
//! call returns.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{
    ClauseKind, GenericArgsRef, Region, TraitRef, Ty, TyKind, TypeVisitableExt, TypingEnv, Upcast,
};
use rustc_span::sym;
use rydshift_ir::island::classification::crossing::{Access, Borrowed, HeldFor, Lend};
use rydshift_ir::island::classification::refusals::{CannotCross, Why};
use rydshift_ir::std_item::{StdTrait, StdType};

use super::proxies::values::is_values_module_of_any;
use super::{Crosser, Refused, Walked};
use crate::resolve::selection::{holds, std_trait_def};

/// The parameters of a function and what it gives back, as their types cross.
pub(super) struct Declared<'item, 'tcx> {
    pub(super) names: &'item [String],
    pub(super) inputs: &'item [Ty<'tcx>],
    pub(super) output: Ty<'tcx>,
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// Keeps what each value the island keeps, among what `def` gives back and what it may store
    /// a borrow in, may borrow of the parameters lent as bytes, as `lends` lends them, for as long
    /// as the value lives (`HeldFor::Values`), what is changed going home once the last of them is
    /// dropped. What holds an `io::Error`, whose payload is the host's for the call alone, cannot
    /// be. A value the island keeps in what is lent is what a reference to it given back
    /// names, where the program holds it.
    pub(super) fn keep_lent(
        &self,
        def: LocalDefId,
        arguments: GenericArgsRef<'tcx>,
        declared: &Declared<'_, 'tcx>,
        lends: &mut [Lend],
    ) -> Result<(), CannotCross> {
        let tcx = self.tcx();
        // The function's own lifetimes are named, as a question of a type they are in needs.
        let signature = tcx.liberate_late_bound_regions(
            def.to_def_id(),
            tcx.fn_sig(def)
                .instantiate(tcx, arguments)
                .skip_normalization(),
        );
        let outlived = self.outlived(def, arguments, signature.inputs(), signature.output());
        self.keep_for_output(signature.inputs(), signature.output(), &outlived, lends)
            .map_err(|refused| CannotCross::Output {
                ty: refused.within(declared.output),
            })?;
        for (index, input) in signature.inputs().iter().enumerate() {
            self.keep_for_stored(signature.inputs(), index, &outlived, lends)
                .map_err(|refused| CannotCross::Parameter {
                    name: declared
                        .names
                        .get(index)
                        .cloned()
                        .unwrap_or_else(|| format!("argument{index}")),
                    ty: refused.within(declared.inputs.get(index).copied().unwrap_or(*input)),
                })?;
        }
        Ok(())
    }

    /// Keeps what the parts of `output` may borrow. An island value keeps what its lifetimes say
    /// the value of the island's it stands for may borrow. A reference to an error trait object,
    /// or to what holds an `io::Error`, keeps what it borrows for as long as the program holds the
    /// error it shows. A reference to a value the island keeps, or to a slice of them, borrows
    /// through the reference, which may point into bytes it was lent, as a value made of them by a
    /// cast of its pointer does; one to a borrow of such a value borrows the export's borrow
    /// through its outer references.
    fn keep_for_output(
        &self,
        inputs: &[Ty<'tcx>],
        output: Ty<'tcx>,
        outlived: &Outlived<'tcx>,
        lends: &mut [Lend],
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        // What an `Arc` keeps may be let go of on another thread, where the island's copy of
        // what it borrows then drops.
        let across = output
            .walk()
            .filter_map(|part| part.as_type())
            .any(|part| matches!(part.kind(), TyKind::Adt(adt, _) if tcx.is_diagnostic_item(sym::Arc, adt.did())));
        for part in output.walk().filter_map(|part| part.as_type()) {
            let never = match part.kind() {
                TyKind::Adt(adt, _)
                    if tcx
                        .opt_parent(adt.did())
                        .is_some_and(|parent| is_values_module_of_any(tcx, parent)) =>
                {
                    None
                }
                // An object the island shares may outlive what the call lent it.
                TyKind::Adt(_, arguments)
                    if matches!(self.std_type(part), Some(StdType::Rc | StdType::Weak))
                        && arguments.types().next().is_some_and(|held| {
                            matches!(held.kind(), TyKind::Dynamic(_, region) if !region.is_static())
                        }) =>
                {
                    Some(Why::BorrowsLent)
                }
                // An error the program is shown where it is borrows what was lent for as long as
                // the program holds it (`keep_parameter`).
                TyKind::Ref(_, borrowed, _)
                    if self.error_object(*borrowed) || self.holds_io_error(*borrowed) =>
                {
                    None
                }
                TyKind::Ref(_, borrowed, _) if self.kept_behind(*borrowed) => None,
                // What it refers to is written with each such value as where the program holds it.
                TyKind::Ref(_, borrowed, _) if self.holds_kept(*borrowed) => None,
                _ if self.holds_unnamed_kept(part) => None,
                _ => continue,
            };
            let borrowed = regions(part);
            for (input, lend) in inputs.iter().zip(lends.iter_mut()) {
                if !outlived.any(&lent_regions(*input, lend), &borrowed) {
                    continue;
                }
                if across && !self.is_send(input.peel_refs()) {
                    return Err(Refused::of(
                        tcx.erase_and_anonymize_regions(part),
                        Some(Why::BorrowsLent),
                    ));
                }
                let why = match &never {
                    Some(why) => why.clone(),
                    None if self.keep_parameter(part, lend) => continue,
                    None => Why::BorrowsLent,
                };
                return Err(Refused::of(
                    tcx.erase_and_anonymize_regions(part),
                    Some(why),
                ));
            }
        }
        Ok(())
    }

    /// Keeps what the function may store in the values the island keeps of the parameter at
    /// `index`: one lent to be changed, or that changes through a shared reference, takes in what
    /// any other parameter borrows for as long as it may. Where one is changed in place, what it
    /// keeps from then on is what the call does (`Lend::Storing`); one given back as a new handle
    /// keeps that as any other given does.
    fn keep_for_stored(
        &self,
        inputs: &[Ty<'tcx>],
        index: usize,
        outlived: &Outlived<'tcx>,
        lends: &mut [Lend],
    ) -> Result<(), Refused> {
        let Some(TyKind::Ref(_, changed, mutability)) = inputs.get(index).map(|input| input.kind())
        else {
            return Ok(());
        };
        let tcx = self.tcx();
        for part in changed.walk().filter_map(|part| part.as_type()) {
            let stored = regions(part);
            // What a function pointer takes, under lifetimes of its own, the value does not hold.
            if stored.is_empty()
                || part.has_escaping_bound_vars()
                || !self.holds_unnamed_kept(part)
                || !mutability.is_mut()
                    && tcx
                        .erase_and_anonymize_regions(part)
                        .is_freeze(tcx, TypingEnv::fully_monomorphized())
            {
                continue;
            }
            let refused = || {
                Refused::of(
                    tcx.erase_and_anonymize_regions(part),
                    Some(Why::BorrowsLent),
                )
            };
            let mut stores = false;
            for (other, (input, lend)) in inputs.iter().zip(lends.iter_mut()).enumerate() {
                if other == index || !outlived.any(&regions(*input), &stored) {
                    continue;
                }
                stores = true;
                if outlived.any(&lent_regions(*input, lend), &stored)
                    && !self.keep_parameter(part, lend)
                {
                    return Err(refused());
                }
            }
            if !stores {
                continue;
            }
            let Some(lend) = lends.get_mut(index) else {
                continue;
            };
            match lend {
                Lend::Handle(Access::Mutable) => *lend = Lend::Storing(Borrowed::Mutable),
                Lend::Handle(Access::Shared) => *lend = Lend::Storing(Borrowed::Shared),
                Lend::Storing(_) | Lend::ChangedParts(_) => {}
                // The value that holds these is not known where they are lent.
                Lend::Handle(Access::Moved | Access::Copied)
                | Lend::HandleReferenced(_)
                | Lend::Elements(_)
                | Lend::Owned
                | Lend::Taken(_)
                | Lend::Lent { .. }
                | Lend::Formatter
                | Lend::Proxy { .. } => return Err(refused()),
            }
        }
        Ok(())
    }

    /// Keeps a parameter lent as `lend` says for `part` of what is given, which may
    /// borrow it, and whether it can be kept. A reference to what is written out again is done
    /// with it once it is.
    fn keep_parameter(&self, part: Ty<'tcx>, lend: &mut Lend) -> bool {
        // An `io::Error` and an error trait object are shown where they are, by a handle the
        // program holds as long as it reads them.
        let is_written = matches!(part.kind(), TyKind::Ref(_, borrowed, _)
            if !self.kept_behind(*borrowed)
                && !self.holds_io_error(*borrowed)
                && !self.error_object(*borrowed));
        match lend {
            // What is changed goes home once the values that borrow it are gone, before which
            // the program cannot reach it (`IslandExport::goes_home`).
            Lend::Lent { held, .. } => {
                *held = match held {
                    HeldFor::Call | HeldFor::Answer if is_written => HeldFor::Answer,
                    HeldFor::Call | HeldFor::Answer | HeldFor::Values => HeldFor::Values,
                    HeldFor::Run => HeldFor::Run,
                };
                true
            }
            // The proxy of a value the program lends is kept, with its entry, for as long.
            Lend::Proxy {
                access: Access::Shared,
                held,
                ..
            } => {
                *held = HeldFor::Values;
                true
            }
            Lend::Owned
            | Lend::Taken(_)
            | Lend::ChangedParts(_)
            | Lend::Handle(_)
            | Lend::Storing(_)
            | Lend::HandleReferenced(_)
            | Lend::Elements(_)
            | Lend::Formatter
            | Lend::Proxy { .. } => false,
        }
    }

    /// Whether `ty` is a value the island keeps, or a struct or an enum that crosses field by
    /// field and may hold one its arguments do not name, which borrows no more than it does.
    fn holds_unnamed_kept(&self, ty: Ty<'tcx>) -> bool {
        self.handle(ty, &mut Walked::default())
            || matches!(ty.kind(), TyKind::Adt(..))
                && self.std_type(ty).is_none()
                && !ty.has_escaping_bound_vars()
                && self.holds_kept(ty)
    }

    /// Whether `ty` is a value the island keeps, or a slice of them, which a reference reaches
    /// where they are.
    fn kept_behind(&self, ty: Ty<'tcx>) -> bool {
        let held = match ty.kind() {
            TyKind::Slice(element) => *element,
            _ => ty,
        };
        self.handle(held, &mut Walked::default())
    }

    /// The lifetimes of `def` that outlive others: those its bounds and those of the structs and
    /// enums in its signature say, and those inside a reference, which outlive its own.
    fn outlived(
        &self,
        def: LocalDefId,
        arguments: GenericArgsRef<'tcx>,
        inputs: &[Ty<'tcx>],
        output: Ty<'tcx>,
    ) -> Outlived<'tcx> {
        let tcx = self.tcx();
        let mut pairs = Vec::new();
        let mut bounded = |clause: ClauseKind<'tcx>| {
            if let ClauseKind::RegionOutlives(outlives) = clause {
                pairs.push((outlives.0, outlives.1));
            }
        };
        for clause in tcx.clauses_of(def).instantiate(tcx, arguments).clauses {
            bounded(clause.skip_normalization().kind().skip_binder());
        }
        let parts = || {
            inputs
                .iter()
                .copied()
                .chain([output])
                .flat_map(|ty| ty.walk())
                .filter_map(|part| part.as_type())
                .filter(|part| !part.has_escaping_bound_vars())
        };
        for part in parts() {
            if let TyKind::Adt(adt, arguments) = part.kind() {
                for clause in tcx
                    .clauses_of(adt.did())
                    .instantiate(tcx, arguments)
                    .clauses
                {
                    bounded(clause.skip_normalization().kind().skip_binder());
                }
            }
        }
        for part in parts() {
            if let TyKind::Ref(region, borrowed, _) = part.kind() {
                pairs.extend(regions(*borrowed).into_iter().map(|inner| (inner, *region)));
            }
        }
        Outlived(pairs)
    }
}

/// Pairs of lifetimes of which the first outlives the second.
struct Outlived<'tcx>(Vec<(Region<'tcx>, Region<'tcx>)>);

impl<'tcx> Outlived<'tcx> {
    /// Whether any of `longer` is one of `shorter`, or outlives one through any number of bounds:
    /// what it borrows may then be borrowed for the other.
    fn any(&self, longer: &[Region<'tcx>], shorter: &[Region<'tcx>]) -> bool {
        let mut reached = longer.to_vec();
        let mut next = 0_usize;
        while let Some(region) = reached.get(next).copied() {
            if shorter.contains(&region) {
                return true;
            }
            for (outlives, outlived) in &self.0 {
                if *outlives == region && !reached.contains(outlived) {
                    reached.push(*outlived);
                }
            }
            next = next.saturating_add(1);
        }
        false
    }
}

/// The lifetimes `ty` names, but for `'static`.
impl<'tcx> Crosser<'_, 'tcx> {
    /// Whether a value of `ty` may be dropped on another thread than the one that made it.
    fn is_send(&self, ty: Ty<'tcx>) -> bool {
        let tcx = self.tcx();
        let ty = tcx.erase_and_anonymize_regions(ty);
        std_trait_def(tcx, StdTrait::Send).is_some_and(|send| {
            holds(
                tcx,
                TypingEnv::fully_monomorphized(),
                TraitRef::new(tcx, send, [ty]).upcast(tcx),
            )
        })
    }
}

fn regions(ty: Ty<'_>) -> Vec<Region<'_>> {
    ty.walk()
        .filter_map(|part| part.as_region())
        .filter(|region| !region.is_static())
        .collect()
}

/// The lifetimes of `input` for which what the export holds for the call is lent, as `lend` lends
/// it. A value the island keeps is lent or taken where it is, and what it borrows it keeps itself;
/// what holds one and is lent to change is the export's through its own reference alone.
fn lent_regions<'tcx>(input: Ty<'tcx>, lend: &Lend) -> Vec<Region<'tcx>> {
    match lend {
        Lend::Handle(_) | Lend::Storing(_) | Lend::Elements(_) | Lend::Taken(_) => Vec::new(),
        Lend::ChangedParts(_) => outer_regions(input, 1),
        Lend::HandleReferenced(through) => outer_regions(input, *through),
        Lend::Owned | Lend::Lent { .. } | Lend::Formatter | Lend::Proxy { .. } => regions(input),
    }
}

/// The lifetimes of the outermost `through` references of `ty`, in order.
fn outer_regions(ty: Ty<'_>, through: u32) -> Vec<Region<'_>> {
    let mut outer = Vec::new();
    let mut current = ty;
    for _ in 0..through {
        let TyKind::Ref(region, inner, _) = current.kind() else {
            break;
        };
        if !region.is_static() {
            outer.push(*region);
        }
        current = *inner;
    }
    outer
}
