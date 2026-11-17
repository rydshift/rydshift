//! The needs in one type, and in one body.

use rustc_hir::Mutability;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::thir::visit::{Visitor, walk_expr, walk_pat};
use rustc_middle::thir::{Expr, ExprKind, Pat, PatKind, Thir};
use rustc_middle::ty::{
    EarlyBinder, GenericArgsRef, Instance, InstanceKind, Ty, TyCtxt, TyKind, TypeVisitableExt,
    TypingEnv, Unnormalized,
};
use rustc_span::Span;
use rydshift_ir::need::{Need, OverriddenMethod};
use rydshift_ir::std_item::StdTrait;

use crate::resolve::host::has_host_attribute;
use crate::resolve::mono::root_instances;
use crate::resolve::paths::{std_key, std_path};

/// The needs of having a value of type `ty`: what the type is made of, through its type
/// arguments, but not through the fields of the structs, enums and unions it names. Those are
/// the needs of their own declarations, and what reads or builds those fields reaches the
/// type's representation.
pub(super) fn type_needs(tcx: TyCtxt<'_>, ty: Ty<'_>, span: Span, sites: &mut Vec<(Need, Span)>) {
    for part in ty.walk().filter_map(|argument| argument.as_type()) {
        let need = match part.kind() {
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

/// The standard functions that read which variant a value is, which is its representation.
const VARIANT_FUNCTIONS: [&str; 3] = [
    "core::mem::discriminant",
    "core::mem::variant_count",
    "core::intrinsics::discriminant_value",
];

/// What one body does that classification needs to know.
#[derive(Default)]
pub(super) struct Scanned {
    pub sites: Vec<(Need, Span)>,
    /// The functions, constants and statics of the crate that the body names.
    pub named: Vec<DefId>,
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
    /// The item the body is checked in, and the instances rustc makes of it, read once a call
    /// through a bound asks for them.
    root: DefId,
    instances: Option<Vec<GenericArgsRef<'tcx>>>,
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

    /// The host binding that naming the function `ty` is the type of reaches, when it is one:
    /// the function itself, or the method of the impl a trait's method selects.
    fn binding(&self, ty: Ty<'tcx>) -> Option<DefId> {
        let TyKind::FnDef(function, arguments) = ty.kind() else {
            return None;
        };
        let is_binding = |def: DefId| has_host_attribute(self.tcx, def);
        if is_binding(*function) {
            return Some(*function);
        }
        self.tcx.trait_of_assoc(*function)?;
        let instance = Instance::try_resolve(
            self.tcx,
            self.typing_env,
            *function,
            arguments.skip_binder(),
        )
        .ok()??;
        match instance.def {
            InstanceKind::Item(target) if is_binding(target) => Some(target),
            _ => None,
        }
    }

    /// The provided method of an iterator trait that naming the function `ty` is the type of
    /// calls through a bound, where an impl of the crate's an instance of the body reaches
    /// writes its own of it.
    fn overridden_through_bound(&mut self, ty: Ty<'tcx>) -> Option<OverriddenMethod> {
        let TyKind::FnDef(function, arguments) = ty.kind() else {
            return None;
        };
        let arguments = arguments.skip_binder();
        if function.is_local() || !arguments.has_param() {
            return None;
        }
        let tcx = self.tcx;
        let trait_def = tcx.trait_of_assoc(*function)?;
        if !matches!(
            StdTrait::parse(&std_path(tcx, trait_def)),
            Some(StdTrait::Iterator | StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator)
        ) || !tcx.defaultness(*function).has_value()
        {
            return None;
        }
        let root = self.root;
        let instances = self
            .instances
            .get_or_insert_with(|| root_instances(tcx, root));
        let typing_env = TypingEnv::fully_monomorphized();
        let reaches_own = instances.iter().any(|instance| {
            let instantiated = EarlyBinder::bind(tcx, arguments)
                .instantiate(tcx, instance)
                .skip_normalization();
            let instantiated = tcx
                .try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(instantiated))
                .unwrap_or(instantiated);
            matches!(
                Instance::try_resolve(tcx, typing_env, *function, instantiated),
                Ok(Some(Instance { def: InstanceKind::Item(target), .. }))
                    if target.is_local() && tcx.impl_of_assoc(target).is_some()
            )
        });
        reaches_own.then(|| OverriddenMethod::named(tcx.item_name(*function).as_str()))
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
        if let ExprKind::NamedConst { def_id, .. } | ExprKind::StaticRef { def_id, .. } = &expr.kind
            && def_id.is_local()
        {
            self.scanned.named.push(*def_id);
        }
        self.touched_by_function(expr.ty, expr.span);
        if let Some(method) = self.overridden_through_bound(expr.ty) {
            self.site(Need::ProvidedOverride(method), expr.span);
        }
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
            ExprKind::Field { lhs, .. } => self.touch_type(self.thir[*lhs].ty, expr.span),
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
        root: tcx.typeck_root_def_id(owner.to_def_id()),
        instances: None,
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
    scan.scanned
}
