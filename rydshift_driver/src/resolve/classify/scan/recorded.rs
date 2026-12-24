//! What a body's scan records as it meets them: the needs at each site, the types it touches
//! and mentions, the pointees whose addresses it may read, and the bodies that end it.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::need::Need;

use super::super::type_needs::{pointer_cast_need, pointer_function_need};
use super::{BodyScan, VARIANT_FUNCTIONS, holds_run};
use crate::resolve::caches::cached_std_function_need;
use crate::resolve::paths::std_key;

impl<'tcx> BodyScan<'_, 'tcx> {
    pub(super) fn site(&mut self, need: Need, span: Span) {
        if !self.scanned.sites.contains(&(need, span)) {
            self.scanned.sites.push((need, span));
        }
    }

    pub(super) fn touch(&mut self, adt: DefId, span: Span) {
        if self.need_island_details && !self.scanned.touched.iter().any(|(known, _)| *known == adt)
        {
            self.scanned.touched.push((adt, span));
        }
    }

    pub(super) fn touch_type(&mut self, ty: Ty<'tcx>, span: Span) {
        if self.need_island_details
            && let TyKind::Adt(adt, _) = ty.kind()
        {
            self.touch(adt.did(), span);
        }
    }

    /// Notes that a pointer to a value of `pointee` is made, whose address may be read where the
    /// body `observes` it.
    pub(super) fn address(&mut self, pointee: Ty<'tcx>, observes: bool) {
        if !self.need_island_details {
            return;
        }
        // What is lent in no run is a copy whose address the body can compare with nothing.
        if observes
            && (holds_run(self.tcx, pointee)
                || self
                    .lent_in_runs
                    .contains(&self.tcx.erase_and_anonymize_regions(pointee)))
        {
            self.scanned.reads_address = true;
        }
        if let TyKind::Adt(adt, _) = pointee.kind() {
            self.scanned.addressed.push(adt.did());
        }
    }

    /// Whether a call of `ty` gives the address of a run or an element of one it is lent, as
    /// `str::as_ptr` and `ptr::from_ref` do, a raw pointer of it made by another crate's code, or
    /// may relate where such runs lie, as code of a crate other than the standard library's that
    /// turns a pointer into an address does (`related.rs`).
    pub(super) fn may_read_address(&self, ty: Ty<'tcx>) -> bool {
        let Some((function, arguments)) = self.callee(ty) else {
            return false;
        };
        if function.is_local() {
            return false;
        }
        let tcx = self.tcx;
        // A call that selects another crate's closure runs it, at the arguments it was selected
        // at; an async closure is lent what its own inputs hold.
        let (inputs, output): (Vec<Ty<'tcx>>, Option<Ty<'tcx>>) = match tcx.def_kind(function) {
            DefKind::Closure => match tcx.type_of(function).skip_binder().kind() {
                TyKind::Closure(..) => {
                    let signature = arguments.as_closure().sig().skip_binder();
                    (signature.inputs().to_vec(), Some(signature.output()))
                }
                TyKind::CoroutineClosure(..) => {
                    let signature = arguments.as_coroutine_closure().coroutine_closure_sig();
                    (vec![signature.skip_binder().tupled_inputs_ty], None)
                }
                _ => return false,
            },
            _ => {
                let signature = tcx
                    .fn_sig(function)
                    .instantiate(tcx, arguments)
                    .skip_binder();
                (signature.inputs().to_vec(), Some(signature.output()))
            }
        };
        let lent_runs = inputs.into_iter().any(|input| {
            holds_run(tcx, input)
                || self
                    .lent_in_runs
                    .contains(&tcx.erase_and_anonymize_regions(input.peel_refs()))
        });
        // Code of another crate that turns a pointer into an address may relate where the runs
        // it is lent lie, as `nom::Offset` does of two pieces of text.
        lent_runs
            && (output.is_some_and(|output| output.is_raw_ptr())
                || (!matches!(
                    tcx.crate_name(function.krate).as_str(),
                    "core" | "alloc" | "std"
                ) && self.resolver.reads_addresses(
                    self.typing_env,
                    function,
                    arguments,
                )))
    }

    pub(super) fn mention(&mut self, ty: Ty<'tcx>) {
        if !self.need_island_details {
            return;
        }
        for part in ty.walk().filter_map(|argument| argument.as_type()) {
            if let TyKind::Adt(adt, _) = part.kind()
                && self.seen_mentioned.insert(adt.did())
            {
                self.scanned.mentioned.push(adt.did());
            }
        }
    }

    /// What naming the function `function` with `arguments` reaches of a type's
    /// representation: a constructor builds a value of its type, and some standard functions
    /// tell the variants of a type apart.
    pub(super) fn touched_by_function(&mut self, ty: Ty<'tcx>, span: Span) {
        let TyKind::FnDef(function, arguments) = ty.kind() else {
            return;
        };
        if let DefKind::Ctor(..) = self.tcx.def_kind(*function) {
            let mut current = Some(*function);
            while let Some(def) = current {
                if matches!(
                    self.tcx.def_kind(def),
                    DefKind::Struct | DefKind::Enum | DefKind::Union
                ) {
                    self.touch(def, span);
                    return;
                }
                current = self.tcx.opt_parent(def);
            }
        } else if !function.is_local()
            && VARIANT_FUNCTIONS.contains(&std_key(self.tcx, *function).as_str())
            && let Some(argument) = arguments.skip_binder().types().next()
        {
            self.touch_type(argument, span);
        }
    }

    /// For `main`, the method of the impl of `Termination` for what it returns, which what
    /// runs the program calls with what it gives back, and what that impl requires.
    pub(super) fn terminated(&mut self, owner: LocalDefId) {
        let tcx = self.tcx;
        let Some(termination) = tcx.lang_items().termination() else {
            return;
        };
        let Some(report) = tcx
            .associated_item_def_ids(termination)
            .iter()
            .copied()
            .find(|item| tcx.item_name(*item).as_str() == "report")
        else {
            return;
        };
        let output = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(owner)
                .instantiate_identity()
                .skip_normalization()
                .output(),
        );
        let (callee, at) = self.selected(report, tcx.mk_args(&[output.into()]));
        self.bounds(callee, at);
        if callee.is_local() {
            self.scanned.named.push(callee);
        } else {
            self.scanned.linked.push(callee);
        }
    }

    /// What a reference `{:p}` writes the address of points at, where `ty` is the type of the
    /// function that shows it.
    pub(super) fn shown_pointee(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::FnDef(function, arguments) = ty.kind() else {
            return None;
        };
        if function.is_local()
            || std_key(self.tcx, *function) != "core::fmt::rt::Argument::new_pointer"
        {
            return None;
        }
        match arguments.skip_binder().types().next()?.kind() {
            TyKind::Ref(_, pointee, _) => Some(*pointee),
            _ => None,
        }
    }

    /// The need of naming the function that `ty` is the type of, called or not.
    pub(super) fn function_need(&self, ty: Ty<'tcx>) -> Option<Need> {
        let TyKind::FnDef(function, arguments) = ty.kind() else {
            return None;
        };
        if self.tcx.is_foreign_item(*function) {
            Some(Need::ForeignItem)
        } else if function.is_local() {
            None
        } else {
            let path = std_key(self.tcx, *function);
            // `{:p}` of a reference or a raw pointer writes the address it holds.
            if path == "core::fmt::rt::Argument::new_pointer"
                && arguments
                    .skip_binder()
                    .types()
                    .next()
                    .is_some_and(|shown| shown.is_ref() || shown.is_raw_ptr())
            {
                return Some(Need::RawPointer);
            }
            // A pointer's `cast` is `as` to a pointer of the type it names.
            if matches!(
                path.as_str(),
                "core::ptr::const_ptr::cast" | "core::ptr::mut_ptr::cast"
            ) {
                let signature = ty.fn_sig(self.tcx).skip_binder();
                return signature
                    .inputs()
                    .first()
                    .and_then(|pointer| pointer_cast_need(self.tcx, *pointer, signature.output()));
            }
            cached_std_function_need(*function, || {
                Need::of_std_function(&path)
                    .or_else(|| pointer_function_need(self.tcx, *function, &path))
            })
        }
    }
}
