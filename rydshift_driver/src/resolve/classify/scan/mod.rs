//! The needs in one type, and in one body.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::thir::visit::{Visitor, walk_expr, walk_pat};
use rustc_middle::thir::{AdtExprBase, Expr, ExprKind, Pat, PatKind, Thir};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{TraitRef, Ty, TyCtxt, TyKind, TypingEnv};
use rustc_span::{Span, sym};
use rydshift_ir::need::Need;

use super::type_needs::pointer_cast_need;
pub(super) use super::type_needs::type_needs;
pub(in crate::resolve) use super::type_needs::{has_needs, static_mut_place};
use crate::resolve::Resolver;
use crate::resolve::classify::crossing::proxies::adapters::is_const_eval_select;
use crate::resolve::host::has_host_attribute;
use crate::resolve::selection::revealed;

mod bounds;
mod handed;
mod observed;
mod recorded;
mod related;

use self::observed::Unobserved;

/// The standard functions that read which variant a value is, which is its representation.
pub(super) const VARIANT_FUNCTIONS: [&str; 3] = [
    "core::mem::discriminant",
    "core::mem::variant_count",
    "core::intrinsics::discriminant_value",
];

/// A value of a struct or an enum built of fields alone: its variant, its fields in the order
/// they are written, which is the order they are evaluated in, and where.
#[derive(Clone)]
pub(super) struct Built {
    pub adt: DefId,
    pub variant: VariantIdx,
    pub order: Vec<FieldIdx>,
    pub span: Span,
}

/// What one body does that classification needs to know.
#[derive(Default)]
pub(super) struct Scanned<'tcx> {
    pub sites: Vec<(Need, Span)>,
    /// The functions, constants and statics of the crate that the body names.
    pub named: Vec<DefId>,
    /// The functions of other crates that the body names, a trait's method as the method of
    /// the impl it selects where the body's types select one.
    pub linked: Vec<DefId>,
    /// Each trait that what the body calls requires of a type, by its bounds at the body's
    /// types, or that the body makes a trait object of a value of a type for, at the trait's
    /// arguments: generic code reaches the methods of that impl through the trait, and only so.
    pub bounds: Vec<TraitRef<'tcx>>,
    /// Each value of a struct or an enum the body builds of fields alone.
    pub built: Vec<Built>,
    /// The structs, enums and unions whose representation the body reaches, whose fields it
    /// reads or builds a value of, or whose variants it tells apart, each with where it first
    /// does.
    pub touched: Vec<(DefId, Span)>,
    /// The structs, enums and unions in the type of anything in the body.
    pub mentioned: Vec<DefId>,
    /// The structs and enums a raw pointer to a value of is made, or a reference to one is
    /// written by `{:p}`: code that may read the address of such a value.
    pub addressed: Vec<DefId>,
    /// Whether the body may read the address of what it is lent where the program has it, text or
    /// a run or an element of one: it makes a raw pointer of one whose address it observes
    /// (`Unobserved`), writes one with `{:p}`, or calls a function that may show such an address
    /// (`may_read_address`).
    pub reads_address: bool,
    /// Whether the body makes a raw pointer of anything, or writes a reference with `{:p}`.
    pub makes_pointer: bool,
    /// The host bindings, of any crate, that the body calls or names, each with where it first
    /// does: operations on a platform an island does not have.
    pub platform: Vec<(DefId, Span)>,
    /// The type of each function pointer the body makes of a function or a closure: what an
    /// island it is handed to calls through a trampoline of its own.
    pub reified: Vec<Ty<'tcx>>,
}

struct BodyScan<'scan, 'tcx> {
    resolver: &'scan Resolver<'tcx>,
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    thir: &'scan Thir<'tcx>,
    scanned: Scanned<'tcx>,
    need_bounds: bool,
    need_island_details: bool,
    seen_bounds: FxHashSet<TraitRef<'tcx>>,
    seen_required: FxHashSet<TraitRef<'tcx>>,
    seen_linked: FxHashSet<DefId>,
    seen_mentioned: FxHashSet<DefId>,
    called: FxHashSet<Span>,
    /// The types of what the body is lent in runs, and of all they hold.
    lent_in_runs: FxHashSet<Ty<'tcx>>,
    /// The pointers whose address the body does not observe.
    unobserved: Unobserved,
}

impl<'scan, 'tcx> Visitor<'scan, 'tcx> for BodyScan<'scan, 'tcx> {
    fn thir(&self) -> &'scan Thir<'tcx> {
        self.thir
    }

    fn visit_expr(&mut self, expr: &'scan Expr<'tcx>) {
        // A `static mut` is read and written in place: the raw pointer rustc reaches it through
        // is no value of the program.
        if let Some(def_id) = static_mut_place(self.tcx, self.thir, expr) {
            type_needs(self.tcx, expr.ty, expr.span, &mut self.scanned.sites);
            self.mention(expr.ty);
            if def_id.is_local() {
                self.scanned.named.push(def_id);
            }
            return;
        }
        if expr.ty.is_raw_ptr() {
            self.scanned.makes_pointer = true;
        }
        // What const code runs of a `const_eval_select` is nothing the program does.
        if let ExprKind::Call { fun, args, .. } = &expr.kind
            && let TyKind::FnDef(selecting, _) = self.thir[*fun].ty.kind()
            && is_const_eval_select(self.tcx, *selecting)
            && let [arguments, _, runtime] = &**args
        {
            type_needs(self.tcx, expr.ty, expr.span, &mut self.scanned.sites);
            self.mention(expr.ty);
            self.visit_expr(&self.thir[*arguments]);
            self.visit_expr(&self.thir[*runtime]);
            return;
        }
        type_needs(self.tcx, expr.ty, expr.span, &mut self.scanned.sites);
        self.mention(expr.ty);
        let mut resolved_callee = None;
        if let TyKind::FnDef(function, arguments) = expr.ty.kind() {
            if self.need_island_details && function.is_local() {
                self.scanned.named.push(*function);
            }
            if (self.need_bounds || self.need_island_details)
                && let Some((callee, at)) = self.callee(expr.ty)
            {
                resolved_callee = Some(callee);
                if callee.is_local() {
                    if self.need_island_details && callee != *function {
                        self.scanned.named.push(callee);
                    }
                } else if self.seen_linked.insert(callee) {
                    self.scanned.linked.push(callee);
                }
                if self.need_bounds {
                    self.bounds(*function, revealed(self.tcx, arguments.skip_binder()));
                    if callee != *function {
                        self.bounds(callee, at);
                    }
                }
            }
            if self.need_island_details {
                let binding = has_host_attribute(self.tcx, *function)
                    .then_some(*function)
                    .or_else(|| {
                        resolved_callee.filter(|target| has_host_attribute(self.tcx, *target))
                    });
                if let Some(binding) = binding
                    && !self
                        .scanned
                        .platform
                        .iter()
                        .any(|(known, _)| *known == binding)
                {
                    self.scanned.platform.push((binding, expr.span));
                }
            }
        }
        if self.need_island_details
            && let ExprKind::NamedConst { def_id, .. } | ExprKind::StaticRef { def_id, .. } =
                &expr.kind
            && def_id.is_local()
        {
            self.scanned.named.push(*def_id);
        }
        if self.need_island_details {
            self.touched_by_function(expr.ty, expr.span);
        }
        match &expr.kind {
            ExprKind::PointerCoercion {
                cast: PointerCoercion::Unsize,
                source,
                ..
            } if self.need_bounds => self.made_object(self.thir[*source].ty, expr.ty),
            ExprKind::Field { lhs, .. } if self.need_island_details => {
                self.touch_type(self.thir[*lhs].ty, expr.span);
            }
            ExprKind::Adt(adt)
                if self.need_island_details && matches!(adt.base, AdtExprBase::None) =>
            {
                self.scanned.built.push(Built {
                    adt: adt.adt_def.did(),
                    variant: adt.variant_index,
                    order: adt.fields.iter().map(|field| field.name).collect(),
                    span: expr.span,
                });
            }
            ExprKind::Adt(adt) if self.need_island_details => {
                self.touch(adt.adt_def.did(), expr.span);
            }
            ExprKind::Cast { source } => {
                let source = self.thir[*source].ty;
                if let Some(need) =
                    pointer_cast_need(self.resolver, self.typing_env, source, expr.ty)
                {
                    self.site(need, expr.span);
                }
                if let (TyKind::Ref(_, pointee, _), TyKind::RawPtr(..)) =
                    (source.kind(), expr.ty.kind())
                {
                    self.address(*pointee, self.unobserved.observes(expr));
                }
            }
            ExprKind::RawBorrow { arg, .. } => {
                self.address(self.thir[*arg].ty, self.unobserved.observes(expr));
            }
            ExprKind::PointerCoercion {
                cast: PointerCoercion::ReifyFnPointer(_) | PointerCoercion::ClosureFnPointer(_),
                ..
            } if self.need_island_details => self.scanned.reified.push(expr.ty),
            ExprKind::PointerCoercion {
                cast: PointerCoercion::ArrayToPointer,
                ..
            } => self.site(Need::PointerMemory, expr.span),
            ExprKind::InlineAsm(_) => self.site(Need::InlineAssembly, expr.span),
            ExprKind::StaticRef { def_id, .. } if self.tcx.is_foreign_item(*def_id) => {
                self.site(Need::ForeignItem, expr.span);
            }
            ExprKind::Call { fun, .. } => {
                let callee = &self.thir[*fun];
                let (callee_ty, callee_span) = (callee.ty, callee.span);
                if let Some(need) = self.function_need(callee_ty) {
                    self.site(need, expr.span);
                    self.called.insert(callee_span);
                }
                if let Some(pointee) = self.shown_pointee(callee_ty) {
                    self.scanned.makes_pointer = true;
                    self.address(pointee, true);
                }
                if self.need_island_details
                    && self.unobserved.observes(expr)
                    && self.may_read_address(callee_ty)
                {
                    self.scanned.reads_address = true;
                }
            }
            _ => {}
        }
        if !self.called.contains(&expr.span)
            && let Some(need) = self.function_need(expr.ty)
        {
            self.site(need, expr.span);
        }
        walk_expr(self, expr);
    }

    fn visit_pat(&mut self, pat: &'scan Pat<'tcx>) {
        type_needs(self.tcx, pat.ty, pat.span, &mut self.scanned.sites);
        self.mention(pat.ty);
        match &pat.kind {
            PatKind::Variant { adt_def, .. } => self.touch(adt_def.did(), pat.span),
            PatKind::Leaf { .. } | PatKind::Constant { .. } => self.touch_type(pat.ty, pat.span),
            _ => {}
        }
        walk_pat(self, pat);
    }
}

/// What the body of `owner` does: the needs in the type of each parameter, pattern and
/// expression and in what each expression does, what it names of the crate, and whose
/// representation it reaches. A closure in it is a body of its own.
pub(super) fn scan_body<'tcx>(
    resolver: &Resolver<'tcx>,
    owner: LocalDefId,
    need_bounds: bool,
    need_island_details: bool,
) -> Scanned<'tcx> {
    let tcx = resolver.tcx;
    let Ok((thir, root)) = tcx.thir_body(owner) else {
        return Scanned::default();
    };
    let thir = thir.borrow();
    let mut scan = BodyScan {
        resolver,
        tcx,
        typing_env: TypingEnv::post_analysis(tcx, owner),
        thir: &thir,
        scanned: Scanned::default(),
        need_bounds,
        need_island_details,
        seen_bounds: FxHashSet::default(),
        seen_required: FxHashSet::default(),
        seen_linked: FxHashSet::default(),
        seen_mentioned: FxHashSet::default(),
        called: FxHashSet::default(),
        lent_in_runs: types_lent_in_runs(tcx, &thir),
        unobserved: if need_island_details {
            Unobserved::of(tcx, &thir)
        } else {
            Unobserved::default()
        },
    };
    for param in &thir.params {
        match &param.pat {
            Some(pat) => scan.visit_pat(pat),
            None => {
                type_needs(
                    tcx,
                    param.ty,
                    param.ty_span.unwrap_or_else(|| tcx.def_span(owner)),
                    &mut scan.scanned.sites,
                );
                scan.mention(param.ty);
            }
        }
    }
    scan.visit_expr(&thir[root]);
    if (need_bounds || need_island_details)
        && tcx
            .entry_fn(())
            .is_some_and(|(main, _)| main == owner.to_def_id())
    {
        scan.terminated(owner);
    }
    scan.scanned
}

/// Whether `ty` is or holds what an island is lent where the program's allocation of it is: text,
/// a slice, a vector or a string (`rydshift_island`'s `wire/lend/`).
pub(super) fn holds_run<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
    ty.walk()
        .filter_map(|part| part.as_type())
        .any(|part| match part.kind() {
            TyKind::Str | TyKind::Slice(_) => true,
            TyKind::Adt(adt, _) => {
                tcx.is_diagnostic_item(sym::Vec, adt.did())
                    || tcx.is_diagnostic_item(sym::String, adt.did())
            }
            _ => false,
        })
}

/// The types within the parameters of `thir` that hold a run, regions erased: a reference to a
/// value of one of them may be to an element of what the body is lent.
fn types_lent_in_runs<'tcx>(tcx: TyCtxt<'tcx>, thir: &Thir<'tcx>) -> FxHashSet<Ty<'tcx>> {
    thir.params
        .iter()
        .filter(|param| holds_run(tcx, param.ty))
        .flat_map(|param| param.ty.walk())
        .filter_map(|part| part.as_type())
        .map(|part| tcx.erase_and_anonymize_regions(part))
        .collect()
}

/// How what the function `def` gives, or hands what it calls of the program's, may borrow text or a
/// run it is lent.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum LentRun {
    /// Neither may borrow one.
    Kept,
    /// What it gives may: a reference to one, or a type that names a lifetime.
    Given,
    /// Only what it hands what it calls may (`handed.rs`), which matters where the program reads
    /// addresses.
    Handed,
}

/// How what the function `def` gives, or hands what it calls of the program's, may borrow text or
/// a run it is lent.
pub(super) fn gives_lent_run(tcx: TyCtxt<'_>, def: LocalDefId) -> LentRun {
    if !matches!(tcx.def_kind(def), DefKind::Fn | DefKind::AssocFn) {
        return LentRun::Kept;
    }
    let signature = tcx
        .fn_sig(def)
        .instantiate_identity()
        .skip_normalization()
        .skip_binder();
    let inputs = signature.inputs();
    if !inputs.iter().any(|input| holds_run(tcx, *input)) {
        return LentRun::Kept;
    }
    let given = signature
        .output()
        .walk()
        .filter_map(|part| part.as_type())
        .any(|part| match part.kind() {
            TyKind::Ref(region, pointee, _) => !region.is_static() && holds_run(tcx, *pointee),
            TyKind::Adt(_, arguments) => arguments.regions().any(|region| !region.is_static()),
            _ => false,
        });
    if given {
        LentRun::Given
    } else if handed::hands_runs(tcx, def, inputs) {
        LentRun::Handed
    } else {
        LentRun::Kept
    }
}
