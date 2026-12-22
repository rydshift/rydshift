//! The needs in one type, and in one body.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::thir::visit::{Visitor, walk_expr, walk_pat};
use rustc_middle::thir::{AdtExprBase, Expr, ExprKind, Pat, PatKind, Thir};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{TraitRef, Ty, TyCtxt, TyKind, TypingEnv};
use rustc_span::Span;
use rydshift_ir::need::Need;

pub(super) use super::type_needs::type_needs;
pub(in crate::resolve) use super::type_needs::{has_needs, static_mut_place};
use super::type_needs::{pointer_cast_need, pointer_function_need};
use crate::resolve::Resolver;
use crate::resolve::caches::cached_std_function_need;
use crate::resolve::classify::crossing::proxies::adapters::is_const_eval_select;
use crate::resolve::host::has_host_attribute;
use crate::resolve::paths::std_key;
use crate::resolve::selection::revealed;

mod bounds;

/// The standard functions that read which variant a value is, which is its representation.
const VARIANT_FUNCTIONS: [&str; 3] = [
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
    /// Whether the body may read the address of text: it makes a raw pointer of one, writes one
    /// with `{:p}`, or calls a function that may show the address of text (`may_read_address`).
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
}

impl<'tcx> BodyScan<'_, 'tcx> {
    fn site(&mut self, need: Need, span: Span) {
        if !self.scanned.sites.contains(&(need, span)) {
            self.scanned.sites.push((need, span));
        }
    }

    fn touch(&mut self, adt: DefId, span: Span) {
        if self.need_island_details && !self.scanned.touched.iter().any(|(known, _)| *known == adt)
        {
            self.scanned.touched.push((adt, span));
        }
    }

    fn touch_type(&mut self, ty: Ty<'tcx>, span: Span) {
        if self.need_island_details
            && let TyKind::Adt(adt, _) = ty.kind()
        {
            self.touch(adt.did(), span);
        }
    }

    /// Notes that the address of a value of `pointee` may be read.
    fn address(&mut self, pointee: Ty<'tcx>) {
        if !self.need_island_details {
            return;
        }
        // Only text is lent where it lies, so only its address shows what a copy changes.
        if holds_text(pointee) {
            self.scanned.reads_address = true;
        }
        if let TyKind::Adt(adt, _) = pointee.kind() {
            self.scanned.addressed.push(adt.did());
        }
    }

    /// Whether a call of `ty` gives the address of text it is lent, as `str::as_ptr` does: a
    /// raw pointer of it, made by another crate's code, whose body is not scanned.
    fn may_read_address(&self, ty: Ty<'tcx>) -> bool {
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
        output.is_some_and(|output| output.is_raw_ptr()) && inputs.into_iter().any(holds_text)
    }

    fn mention(&mut self, ty: Ty<'tcx>) {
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
    fn touched_by_function(&mut self, ty: Ty<'tcx>, span: Span) {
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
    fn terminated(&mut self, owner: LocalDefId) {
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
    fn shown_pointee(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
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
    fn function_need(&self, ty: Ty<'tcx>) -> Option<Need> {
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
            cached_std_function_need(*function, || {
                Need::of_std_function(&path)
                    .or_else(|| pointer_function_need(self.tcx, *function, &path))
            })
        }
    }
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
                if let Some(need) = pointer_cast_need(self.tcx, source, expr.ty) {
                    self.site(need, expr.span);
                }
                if let (TyKind::Ref(_, pointee, _), TyKind::RawPtr(..)) =
                    (source.kind(), expr.ty.kind())
                {
                    self.address(*pointee);
                }
            }
            ExprKind::RawBorrow { arg, .. } => self.address(self.thir[*arg].ty),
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
                    self.address(pointee);
                }
                if self.need_island_details && self.may_read_address(callee_ty) {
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

/// Whether `ty` holds text, or the bytes of text.
fn holds_text(ty: Ty<'_>) -> bool {
    ty.walk()
        .filter_map(|part| part.as_type())
        .any(|part| match part.kind() {
            TyKind::Str => true,
            TyKind::Slice(element) => {
                matches!(element.kind(), TyKind::Uint(rustc_middle::ty::UintTy::U8))
            }
            _ => false,
        })
}
