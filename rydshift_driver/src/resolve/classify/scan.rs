//! The needs in one type, and in one body.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_hir::Mutability;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::thir::visit::{Visitor, walk_expr, walk_pat};
use rustc_middle::thir::{AdtExprBase, Expr, ExprKind, Pat, PatKind, Thir};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::fast_reject::{SimplifiedType, TreatParams, simplify_type};
use rustc_middle::ty::{
    EarlyBinder, GenericArgsRef, Instance, InstanceKind, Ty, TyCtxt, TyKind, TypingEnv,
    Unnormalized,
};
use rustc_span::{DUMMY_SP, Span};
use rustc_type_ir::elaborate::supertrait_def_ids;
use rydshift_ir::need::Need;

use crate::resolve::host::has_host_attribute;
use crate::resolve::paths::std_key;
use crate::resolve::selection::revealed;

/// The needs of having a value of type `ty`: what the type is made of, through its type
/// arguments, but not through the fields of the structs, enums and unions it names. Those are
/// the needs of their own declarations, and what reads or builds those fields reaches the
/// type's representation. A `PhantomData` holds no value of the type it names, so it needs
/// nothing of it.
pub(super) fn type_needs(tcx: TyCtxt<'_>, ty: Ty<'_>, span: Span, sites: &mut Vec<(Need, Span)>) {
    let mut parts = ty.walk();
    while let Some(argument) = parts.next() {
        let Some(part) = argument.as_type() else {
            continue;
        };
        let need = match part.kind() {
            TyKind::Adt(adt, _) if adt.is_phantom_data() => {
                parts.skip_current_subtree();
                continue;
            }
            TyKind::RawPtr(..) => Need::RawPointer,
            // A vector the processor works on whole, whoever declared it.
            TyKind::Adt(..) if part.is_simd() => Need::Simd,
            TyKind::Adt(adt, _) if !adt.did().is_local() => {
                match Need::of_std_type(&std_key(tcx, adt.did())) {
                    Some(need) => need,
                    None => continue,
                }
            }
            TyKind::Foreign(_) => Need::ForeignItem,
            _ => continue,
        };
        if !sites.contains(&(need, span)) {
            sites.push((need, span));
        }
    }
}

/// Whether having a value of type `ty` needs anything a back end may not express.
pub(in crate::resolve) fn has_needs(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    let mut sites = Vec::new();
    type_needs(tcx, ty, DUMMY_SP, &mut sites);
    !sites.is_empty()
}

/// The standard functions that read which variant a value is, which is its representation.
const VARIANT_FUNCTIONS: [&str; 3] = [
    "core::mem::discriminant",
    "core::mem::variant_count",
    "core::intrinsics::discriminant_value",
];

/// A value of a struct or an enum built of fields alone: its variant, its fields in the order
/// they are written, which is the order they are evaluated in, and where.
pub(super) struct Built {
    pub adt: DefId,
    pub variant: VariantIdx,
    pub order: Vec<FieldIdx>,
    pub span: Span,
}

/// What one body does that classification needs to know.
#[derive(Default)]
pub(super) struct Scanned {
    pub sites: Vec<(Need, Span)>,
    /// The functions, constants and statics of the crate that the body names.
    pub named: Vec<DefId>,
    /// The functions of other crates that the body names, a trait's method as the method of
    /// the impl it selects where the body's types select one.
    pub linked: Vec<DefId>,
    /// Each trait that what the body calls requires of a type, by its bounds at the body's
    /// types, or that the body makes a trait object of a value of a type for, with that type
    /// as rustc simplifies it: generic code reaches the methods of that impl through the trait,
    /// and only so.
    pub bounds: Vec<(DefId, SimplifiedType)>,
    /// Each value of a struct or an enum the body builds of fields alone.
    pub built: Vec<Built>,
    /// The structs, enums and unions whose representation the body reaches, whose fields it
    /// reads or builds a value of, or whose variants it tells apart, each with where it first
    /// does.
    pub touched: Vec<(DefId, Span)>,
    /// The structs, enums and unions in the type of anything in the body.
    pub mentioned: Vec<DefId>,
    /// The host bindings, of any crate, that the body calls or names, each with where it first
    /// does: operations on a platform an island does not have.
    pub platform: Vec<(DefId, Span)>,
}

struct BodyScan<'scan, 'tcx> {
    tcx: TyCtxt<'tcx>,
    typing_env: TypingEnv<'tcx>,
    thir: &'scan Thir<'tcx>,
    scanned: Scanned,
    /// Where a function is named as the callee of a call whose need is already charged to
    /// the call.
    called: Vec<Span>,
}

impl<'tcx> BodyScan<'_, 'tcx> {
    fn site(&mut self, need: Need, span: Span) {
        if !self.scanned.sites.contains(&(need, span)) {
            self.scanned.sites.push((need, span));
        }
    }

    /// That the body reaches the representation of `adt` at `span`.
    fn touch(&mut self, adt: DefId, span: Span) {
        if !self.scanned.touched.iter().any(|(known, _)| *known == adt) {
            self.scanned.touched.push((adt, span));
        }
    }

    /// That the body reaches the representation of `ty` at `span`.
    fn touch_type(&mut self, ty: Ty<'tcx>, span: Span) {
        if let TyKind::Adt(adt, _) = ty.kind() {
            self.touch(adt.did(), span);
        }
    }

    /// That something in the body has a value of type `ty`.
    fn mention(&mut self, ty: Ty<'tcx>) {
        for part in ty.walk().filter_map(|argument| argument.as_type()) {
            if let TyKind::Adt(adt, _) = part.kind()
                && !self.scanned.mentioned.contains(&adt.did())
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

    /// The function that naming the function `ty` is the type of reaches, at the arguments it
    /// is reached at: the function itself, or the method of the impl a trait's method selects
    /// where the body's types select one.
    fn callee(&self, ty: Ty<'tcx>) -> Option<(DefId, GenericArgsRef<'tcx>)> {
        let TyKind::FnDef(function, arguments) = ty.kind() else {
            return None;
        };
        Some(self.selected(*function, revealed(self.tcx, arguments.skip_binder())))
    }

    /// The function a call of `function` at `arguments` reaches: itself, or the method of the
    /// impl a trait's method selects where the arguments select one.
    fn selected(
        &self,
        function: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> (DefId, GenericArgsRef<'tcx>) {
        if self.tcx.trait_of_assoc(function).is_none() {
            return (function, arguments);
        }
        // An error resolving it is one rustc has reported, and the trait's method stands.
        let selected = Instance::try_resolve(self.tcx, self.typing_env, function, arguments)
            .ok()
            .flatten();
        match selected {
            Some(Instance {
                def: InstanceKind::Item(target),
                args,
            }) => (target, args),
            Some(_) | None => (function, arguments),
        }
    }

    /// Records each trait that `function`, reached at `arguments`, requires of a struct or an
    /// enum: its bounds at those arguments, with what they project normalized.
    fn bounds(&mut self, function: DefId, arguments: GenericArgsRef<'tcx>) {
        let tcx = self.tcx;
        for clause in tcx.param_env(function).caller_bounds() {
            let Some(bound) = EarlyBinder::bind(tcx, clause)
                .instantiate(tcx, arguments)
                .skip_normalization()
                .as_trait_clause()
            else {
                continue;
            };
            let bounded = tcx.instantiate_bound_regions_with_erased(bound.self_ty());
            // A type rustc cannot normalize here is one it has reported, or one no impl of
            // the crate's selects, and the bound stands as written.
            let bounded = tcx
                .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(bounded))
                .unwrap_or(bounded);
            self.bound(bound.def_id(), bounded);
        }
    }

    /// Records that the body reaches the impl of `bound` for `ty` through the trait, where
    /// `ty` is a type of its own and no parameter of the body's.
    fn bound(&mut self, bound: DefId, ty: Ty<'tcx>) {
        if let Some(simplified) = simplify_type(self.tcx, ty, TreatParams::InstantiateWithInfer)
            && !self.scanned.bounds.contains(&(bound, simplified))
        {
            self.scanned.bounds.push((bound, simplified));
        }
    }

    /// Records the traits of the trait object that `source` is made into as `target`, and the
    /// traits those require: the impls of each for the type behind `source` are reached through
    /// the object's vtable.
    fn made_object(&mut self, source: Ty<'tcx>, target: Ty<'tcx>) {
        let (mut source, mut target) = (source, target);
        loop {
            match (source.kind(), target.kind()) {
                (TyKind::Ref(_, behind, _), TyKind::Ref(_, object, _))
                | (TyKind::RawPtr(behind, _), TyKind::RawPtr(object, _)) => {
                    (source, target) = (*behind, *object);
                }
                (TyKind::Adt(held, behind), TyKind::Adt(holder, object))
                    if held.did() == holder.did() =>
                {
                    let (Some(behind), Some(object)) =
                        (behind.types().next(), object.types().next())
                    else {
                        return;
                    };
                    (source, target) = (behind, object);
                }
                (TyKind::Dynamic(..), _) => return,
                (_, TyKind::Dynamic(traits, ..)) => {
                    let Some(principal) = traits.principal_def_id() else {
                        return;
                    };
                    for bound in supertrait_def_ids(self.tcx, principal) {
                        self.bound(bound, source);
                    }
                    return;
                }
                _ => return,
            }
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

    /// The host binding that naming the function `ty` is the type of reaches, when it is one:
    /// the function itself, or the method of the impl a trait's method selects.
    fn binding(&self, ty: Ty<'tcx>) -> Option<DefId> {
        let TyKind::FnDef(function, _) = ty.kind() else {
            return None;
        };
        if has_host_attribute(self.tcx, *function) {
            return Some(*function);
        }
        self.callee(ty)
            .map(|(target, _)| target)
            .filter(|target| has_host_attribute(self.tcx, *target))
    }

    /// The need of naming the function that `ty` is the type of, called or not.
    fn function_need(&self, ty: Ty<'tcx>) -> Option<Need> {
        let TyKind::FnDef(function, _) = ty.kind() else {
            return None;
        };
        if self.tcx.is_foreign_item(*function) {
            Some(Need::ForeignItem)
        } else if function.is_local() {
            None
        } else {
            Need::of_std_function(&std_key(self.tcx, *function))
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
        type_needs(self.tcx, expr.ty, expr.span, &mut self.scanned.sites);
        self.mention(expr.ty);
        if let TyKind::FnDef(function, _) = expr.ty.kind()
            && function.is_local()
        {
            self.scanned.named.push(*function);
        }
        if let TyKind::FnDef(function, arguments) = expr.ty.kind()
            && let Some((callee, at)) = self.callee(expr.ty)
        {
            if callee.is_local() {
                if callee != *function {
                    self.scanned.named.push(callee);
                }
            } else if !self.scanned.linked.contains(&callee) {
                self.scanned.linked.push(callee);
            }
            self.bounds(*function, revealed(self.tcx, arguments.skip_binder()));
            if callee != *function {
                self.bounds(callee, at);
            }
        }
        if let ExprKind::NamedConst { def_id, .. } | ExprKind::StaticRef { def_id, .. } = &expr.kind
            && def_id.is_local()
        {
            self.scanned.named.push(*def_id);
        }
        self.touched_by_function(expr.ty, expr.span);
        if let Some(binding) = self.binding(expr.ty)
            && !self
                .scanned
                .platform
                .iter()
                .any(|(known, _)| *known == binding)
        {
            self.scanned.platform.push((binding, expr.span));
        }
        match &expr.kind {
            ExprKind::PointerCoercion {
                cast: PointerCoercion::Unsize,
                source,
                ..
            } => self.made_object(self.thir[*source].ty, expr.ty),
            ExprKind::Field { lhs, .. } => self.touch_type(self.thir[*lhs].ty, expr.span),
            // A value built of fields alone may be built by a constructor in the island, where
            // the type keeps its values; one that takes the rest of another reads its fields.
            ExprKind::Adt(adt) if matches!(adt.base, AdtExprBase::None) => {
                self.scanned.built.push(Built {
                    adt: adt.adt_def.did(),
                    variant: adt.variant_index,
                    order: adt.fields.iter().map(|field| field.name).collect(),
                    span: expr.span,
                });
            }
            ExprKind::Adt(adt) => self.touch(adt.adt_def.did(), expr.span),
            ExprKind::InlineAsm(_) => self.site(Need::InlineAssembly, expr.span),
            ExprKind::StaticRef { def_id, .. } if self.tcx.is_foreign_item(*def_id) => {
                self.site(Need::ForeignItem, expr.span);
            }
            // A call is where the need is: the whole of it, not only the path it names.
            ExprKind::Call { fun, .. } => {
                let callee = &self.thir[*fun];
                if let Some(need) = self.function_need(callee.ty) {
                    self.site(need, expr.span);
                    self.called.push(callee.span);
                }
            }
            _ => {}
        }
        // A function that is named and not called is a value of its own type.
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

/// The `static mut` that `expr` is the place of, when it is one: rustc reaches it by
/// dereferencing a raw pointer to it.
pub(in crate::resolve) fn static_mut_place(
    tcx: TyCtxt<'_>,
    thir: &Thir<'_>,
    expr: &Expr<'_>,
) -> Option<DefId> {
    let ExprKind::Deref { arg } = &expr.kind else {
        return None;
    };
    let ExprKind::StaticRef { def_id, .. } = &thir[*arg].kind else {
        return None;
    };
    (tcx.static_mutability(*def_id) == Some(Mutability::Mut) && !tcx.is_foreign_item(*def_id))
        .then_some(*def_id)
}

/// What the body of `owner` does: the needs in the type of each parameter, pattern and
/// expression and in what each expression does, what it names of the crate, and whose
/// representation it reaches. A closure in it is a body of its own.
pub(super) fn scan_body(tcx: TyCtxt<'_>, owner: LocalDefId) -> Scanned {
    let Ok((thir, root)) = tcx.thir_body(owner) else {
        return Scanned::default();
    };
    let thir = thir.borrow();
    let mut scan = BodyScan {
        tcx,
        typing_env: TypingEnv::post_analysis(tcx, owner),
        thir: &thir,
        scanned: Scanned::default(),
        called: Vec::new(),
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
    if tcx
        .entry_fn(())
        .is_some_and(|(main, _)| main == owner.to_def_id())
    {
        scan.terminated(owner);
    }
    scan.scanned
}
