//! The pieces `clone_into` is written of: locals bound, read and borrowed, and the standard
//! library's calls it makes.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::fast_reject::SimplifiedType;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::body::Statement;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::LocalId;

use super::super::super::body::BodyResolver;
use super::super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// `value` bound to a local of its own, by a statement pushed onto `statements`.
    pub(super) fn let_bound(
        &mut self,
        statements: &mut Vec<Statement>,
        name: &str,
        value: Expression,
        span: Span,
    ) -> LocalId {
        let local = self.declare(None, name, value.ty.clone(), false, span);
        statements.push(Statement::Let {
            pattern: Pattern::Binding {
                local,
                read: BindingRead::Move,
            },
            initializer: Some(Box::new(value)),
            otherwise: None,
        });
        local
    }

    /// The local `local` of type `ty`, read.
    pub(super) fn local_read(&self, local: LocalId, ty: Ty<'tcx>, span: Span) -> Expression {
        Expression {
            span: self.resolver.span(span),
            ty: self.ty(ty, span),
            kind: ExpressionKind::Local(local),
        }
    }

    /// `&mut *local`, where `local` is a mutable reference of type `ty`.
    pub(super) fn mut_reborrow(&self, local: LocalId, ty: Ty<'tcx>, span: Span) -> Expression {
        self.borrow_through(local, ty, ty, true, span)
    }

    /// `&*local`, of type `shared`, where `local` is a mutable reference of type `ty`.
    pub(super) fn shared_reborrow(
        &self,
        local: LocalId,
        ty: Ty<'tcx>,
        shared: Ty<'tcx>,
        span: Span,
    ) -> Expression {
        self.borrow_through(local, ty, shared, false, span)
    }

    /// A borrow of type `borrow` of what the reference `local`, of type `ty`, refers to.
    pub(super) fn borrow_through(
        &self,
        local: LocalId,
        ty: Ty<'tcx>,
        borrow: Ty<'tcx>,
        mutable: bool,
        span: Span,
    ) -> Expression {
        let at = self.resolver.span(span);
        let referred = match ty.kind() {
            TyKind::Ref(_, referred, _) => *referred,
            _ => ty,
        };
        Expression {
            span: at,
            ty: self.ty(borrow, span),
            kind: ExpressionKind::Borrow {
                mutable,
                place: Box::new(Expression {
                    span: at,
                    ty: self.ty(referred, span),
                    kind: ExpressionKind::Deref(Box::new(self.local_read(local, ty, span))),
                }),
            },
        }
    }

    /// A call of the function of the standard library `function` at `generic_args`, handed
    /// `operands`, each with its type, giving `output`, as part of the call at `site`.
    pub(super) fn library_part(
        &mut self,
        function: Option<DefId>,
        generic_args: GenericArgsRef<'tcx>,
        operands: Vec<(Expression, Ty<'tcx>)>,
        output: Ty<'tcx>,
        site: &CallSite<'tcx>,
    ) -> Expression {
        let span = site.span;
        let types: Vec<Ty<'tcx>> = operands.iter().map(|(_, ty)| *ty).collect();
        let part = CallSite {
            span,
            fn_span: site.fn_span,
            output,
            operands: types.clone(),
            underlying: types,
            thir: None,
        };
        let Some(function) = function else {
            return self.unsupported_call(
                &part,
                "`ToOwned::clone_into`'s impl, which calls what is not in the standard library",
            );
        };
        let caller = match self.resolved_trait_method(function, generic_args) {
            Some((_, target, selected)) => self.call_caller(target, selected, site.fn_span),
            None => self.call_caller(function, generic_args, site.fn_span),
        };
        let mark = self.pending_mark();
        let mut kind = match self.std_library_call(
            &part,
            (function, generic_args),
            CallOperands::Resolved(operands.into_iter().map(|(operand, _)| operand).collect()),
            None,
        ) {
            Ok(kind) => kind,
            Err(refused) => {
                self.claim_pending(mark, None);
                return *refused;
            }
        };
        // Each part reports where the call of `clone_into` was made, as the call itself does.
        if let ExpressionKind::Call { call, .. } = &mut kind {
            call.caller = caller;
            call.site = call.site.or(Some(self.caller(site.fn_span)));
        }
        let made = Expression {
            span: self.resolver.span(span),
            ty: self.ty(output, span),
            kind,
        };
        self.claim_pending(mark, Some(made.span));
        made
    }

    /// The method `name` of an impl of the standard library's type `owner` of its own.
    pub(super) fn inherent_method(&self, owner: DefId, name: &str) -> Option<DefId> {
        let tcx = self.resolver.tcx;
        tcx.inherent_impls(owner)
            .iter()
            .flat_map(|implementation| tcx.associated_item_def_ids(*implementation))
            .copied()
            .find(|item| tcx.item_name(*item).as_str() == name)
    }

    /// The method `name` of the trait `owner`.
    pub(super) fn trait_member(&self, owner: DefId, name: &str) -> Option<DefId> {
        let tcx = self.resolver.tcx;
        tcx.associated_item_def_ids(owner)
            .iter()
            .copied()
            .find(|item| tcx.item_name(*item).as_str() == name)
    }

    /// The method `name` of the impls of slices of the standard library.
    pub(super) fn slice_method(&self, name: &str) -> Option<DefId> {
        let tcx = self.resolver.tcx;
        tcx.incoherent_impls(SimplifiedType::Slice)
            .iter()
            .flat_map(|implementation| tcx.associated_item_def_ids(*implementation))
            .copied()
            .find(|item| tcx.item_name(*item).as_str() == name)
    }
}
