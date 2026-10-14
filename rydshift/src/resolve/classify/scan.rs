//! The needs in one type, and in one body.

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::thir::visit::{Visitor, walk_expr, walk_pat};
use rustc_middle::thir::{Expr, ExprKind, Pat, Thir};
use rustc_middle::ty::{Ty, TyCtxt, TyKind};
use rustc_span::Span;

use crate::ir::need::Need;
use crate::resolve::paths::std_key;

/// The needs of having a value of type `ty`: what the type is made of, through its type
/// arguments, but not through the fields of the structs and enums it names. Those are the
/// needs of their own declarations.
pub(super) fn type_needs(ty: Ty<'_>, span: Span, sites: &mut Vec<(Need, Span)>) {
    for part in ty.walk().filter_map(|argument| argument.as_type()) {
        let need = match part.kind() {
            TyKind::RawPtr(..) => Need::RawPointer,
            TyKind::Adt(adt, _) if adt.is_union() && adt.did().is_local() => Need::Union,
            // A vector the processor works on whole, whoever declared it.
            TyKind::Adt(..) if part.is_simd() => Need::Simd,
            TyKind::Foreign(_) => Need::ForeignItem,
            _ => continue,
        };
        if !sites.contains(&(need, span)) {
            sites.push((need, span));
        }
    }
}

struct BodyScan<'scan, 'tcx> {
    tcx: TyCtxt<'tcx>,
    thir: &'scan Thir<'tcx>,
    sites: &'scan mut Vec<(Need, Span)>,
    /// Where a function is named as the callee of a call whose need is already charged to
    /// the call.
    called: Vec<Span>,
    /// The functions, constants and statics of the crate that the body names.
    named: &'scan mut Vec<DefId>,
}

impl<'tcx> BodyScan<'_, 'tcx> {
    fn site(&mut self, need: Need, span: Span) {
        if !self.sites.contains(&(need, span)) {
            self.sites.push((need, span));
        }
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
        type_needs(expr.ty, expr.span, self.sites);
        if let TyKind::FnDef(function, _) = expr.ty.kind()
            && function.is_local()
        {
            self.named.push(*function);
        }
        if let ExprKind::NamedConst { def_id, .. } | ExprKind::StaticRef { def_id, .. } = &expr.kind
            && def_id.is_local()
        {
            self.named.push(*def_id);
        }
        match &expr.kind {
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
        type_needs(pat.ty, pat.span, self.sites);
        walk_pat(self, pat);
    }
}

/// The needs in the body of `owner`: in the type of each parameter, pattern and expression,
/// and in what each expression does. A closure in it is a body of its own. What the body
/// names of the crate's own functions, constants and statics is added to `named`.
pub(super) fn scan_body(
    tcx: TyCtxt<'_>,
    owner: LocalDefId,
    sites: &mut Vec<(Need, Span)>,
    named: &mut Vec<DefId>,
) {
    let Ok((thir, root)) = tcx.thir_body(owner) else {
        return;
    };
    let thir = thir.borrow();
    let mut scan = BodyScan {
        tcx,
        thir: &thir,
        sites,
        called: Vec::new(),
        named,
    };
    for param in &thir.params {
        match &param.pat {
            Some(pat) => scan.visit_pat(pat),
            None => type_needs(
                param.ty,
                param.ty_span.unwrap_or_else(|| tcx.def_span(owner)),
                scan.sites,
            ),
        }
    }
    scan.visit_expr(&thir[root]);
}
