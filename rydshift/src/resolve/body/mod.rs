//! One body: its locals, blocks, statements and patterns.

mod bindings;
mod moves;
mod patterns;
pub(in crate::resolve) mod proofs;
mod temporaries;

use rustc_ast::ByRef;
use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::DefId;
use rustc_middle::middle::region;
use rustc_middle::thir::{BlockId, ExprId, LocalVarId, Pat, PatKind, StmtKind, Thir};
use rustc_middle::ty::{Ty, TyKind, TypingEnv};
use rustc_span::Span;

use super::Resolver;
use super::for_loops::ForIterable;
use crate::ir::body::{Block, Body, Local, LocalInitialization, LocalUsage, Statement};
use crate::ir::expression::{Expression, ExpressionKind};
use crate::ir::item::Param;
use crate::ir::std_item::StdTrait;
use crate::ir::symbol::{LocalId, ScopeId, SpanId, TargetId};
use crate::ir::types::Type;

pub struct BodyResolver<'r, 'tcx> {
    pub resolver: &'r Resolver<'tcx>,
    pub thir: &'r Thir<'tcx>,
    pub(super) typing_env: TypingEnv<'tcx>,
    pub(super) owner: DefId,
    pub(super) locals: Vec<Local>,
    pub(super) local_ids: FxHashMap<LocalVarId, LocalId>,
    targets: FxHashMap<region::Scope, TargetId>,
    next_target: usize,
    /// The scopes a temporary of this body, or of a closure in it, is dropped at the end of.
    pub(super) temporary_scopes: FxHashMap<region::Scope, ScopeId>,
}

impl<'r, 'tcx> BodyResolver<'r, 'tcx> {
    pub fn new(resolver: &'r Resolver<'tcx>, thir: &'r Thir<'tcx>, owner: DefId) -> Self {
        BodyResolver {
            resolver,
            thir,
            typing_env: TypingEnv::post_analysis(resolver.tcx, owner),
            owner,
            locals: Vec::new(),
            local_ids: FxHashMap::default(),
            targets: FxHashMap::default(),
            next_target: 0,
            temporary_scopes: FxHashMap::default(),
        }
    }

    pub fn finish(mut self, value: Expression) -> Body {
        let moves = moves::record_local_usage(&value, &mut self.locals);
        Body {
            locals: self.locals,
            unsupported_moves: moves.unsupported,
            partial_moves: moves.partial,
            value,
        }
    }

    pub(super) fn record_capture(&mut self, local: LocalId, span: SpanId) {
        moves::record_capture(local, span, &mut self.locals);
    }

    pub fn ty(&self, ty: Ty<'tcx>, span: Span) -> Type {
        self.resolver.resolve_type(ty, span)
    }

    pub(super) fn declare(
        &mut self,
        var: Option<LocalVarId>,
        name: &str,
        ty: Type,
        mutable: bool,
        span: Span,
    ) -> LocalId {
        let id = LocalId(self.locals.len());
        self.locals.push(Local {
            name: name.to_string(),
            ty,
            mutable,
            span: self.resolver.span(span),
            usage: LocalUsage {
                initialization: LocalInitialization::Initialized,
                moves: Vec::new(),
                capture: None,
            },
            extended: None,
        });
        if let Some(var) = var {
            self.local_ids.insert(var, id);
        }
        id
    }

    pub fn local(&self, var: LocalVarId) -> Option<LocalId> {
        self.local_ids.get(&var).copied()
    }

    pub fn break_target(&self, scope: region::Scope) -> Option<TargetId> {
        self.targets.get(&scope).copied()
    }

    fn new_target(&mut self) -> TargetId {
        let id = TargetId(self.next_target);
        self.next_target = self.next_target.saturating_add(1);
        id
    }

    pub fn loop_expression(
        &mut self,
        scope: Option<region::Scope>,
        body: ExprId,
    ) -> ExpressionKind {
        let id = self.new_target();
        if let Some(scope) = scope {
            self.targets.insert(scope, id);
        }
        let body = Box::new(self.expr(body));
        if let Some(scope) = scope {
            self.targets.remove(&scope);
        }
        ExpressionKind::Loop { id, body }
    }

    /// A labelled block: a `break` names it by the block's own scope.
    pub fn labelled_block(&mut self, block: BlockId, ty: Type, span: SpanId) -> ExpressionKind {
        let id = self.new_target();
        let scope = self.thir[block].region_scope;
        self.targets.insert(scope, id);
        let kind = ExpressionKind::Block(self.block(block));
        self.targets.remove(&scope);
        ExpressionKind::Labelled {
            id,
            body: Box::new(Expression { kind, ty, span }),
        }
    }

    pub fn for_expression(
        &mut self,
        scope: Option<region::Scope>,
        iterable: ForIterable,
        pattern: &Pat<'tcx>,
        body: ExprId,
    ) -> ExpressionKind {
        let id = self.new_target();
        if let Some(scope) = scope {
            self.targets.insert(scope, id);
        }
        // The standard library's collections and iterators are looped over as they are. Any
        // other iterator is made by its own `into_iter` and yields through its own `next`.
        let iterator_ty = self.thir[iterable.iterator].ty;
        let span = self.thir[iterable.iterator].span;
        let own = match iterator_ty.peel_refs().kind() {
            TyKind::Adt(adt, _) => self.resolver.is_user(adt.did()),
            TyKind::Param(_) | TyKind::Alias(..) => true,
            _ => false,
        };
        let (iterable, iterator) = if own {
            (
                self.expr(iterable.iterator),
                Some(self.prove(StdTrait::Iterator, iterator_ty, &[], span)),
            )
        } else {
            (self.expr(iterable.collection), None)
        };
        let iterable = Box::new(iterable);
        let pattern = self.pattern(pattern);
        let body = Box::new(self.expr(body));
        if let Some(scope) = scope {
            self.targets.remove(&scope);
        }
        ExpressionKind::For {
            id,
            pattern,
            iterable,
            body,
            iterator,
        }
    }

    pub fn params(&mut self, skip_environment: bool) -> Vec<Param> {
        let thir = self.thir;
        let mut params = Vec::new();
        for (index, param) in thir.params.iter().enumerate() {
            if skip_environment && index == 0 {
                continue;
            }
            let span = param
                .pat
                .as_deref()
                .map_or(rustc_span::DUMMY_SP, |pattern| pattern.span);
            let ty = self.ty(param.ty, span);
            let (local, pattern) = match param.pat.as_deref().map(|pattern| &pattern.kind) {
                Some(PatKind::Binding {
                    var,
                    name,
                    mode,
                    subpattern: None,
                    ..
                }) if mode.0 == ByRef::No => (
                    self.declare(Some(*var), name.as_str(), ty.clone(), mode.1.is_mut(), span),
                    None,
                ),
                Some(PatKind::Wild | PatKind::Missing) | None => {
                    (self.declare(None, "_", ty.clone(), false, span), None)
                }
                Some(_) => {
                    let local = self.declare(None, "parameter", ty.clone(), false, span);
                    let pattern = param.pat.as_deref().map(|pattern| self.pattern(pattern));
                    (local, pattern)
                }
            };
            if pattern.as_ref().is_some_and(moves::pattern_moves)
                && let Some(declared) = self.locals.get_mut(local.0)
            {
                declared.usage.moves.push(self.resolver.span(span));
            }
            params.push(Param {
                local,
                ty,
                span: self.resolver.span(span),
                pattern,
            });
        }
        params
    }

    pub fn block(&mut self, block: BlockId) -> Block {
        let thir = self.thir;
        let mut statements = Vec::new();
        for statement in thir[block].stmts.iter() {
            match &thir[*statement].kind {
                StmtKind::Expr { expr, scope } => {
                    let value = self.expr(*expr);
                    let value = self.held(*expr, value);
                    statements.push(Statement::Expression(self.close_scope(*scope, value)));
                }
                StmtKind::Let {
                    pattern,
                    initializer,
                    else_block,
                    init_scope,
                    remainder_scope,
                    ..
                } => {
                    let value = initializer.map(|initializer| self.expr(initializer));
                    let consumed = self.pattern_consumes(pattern);
                    let declared = pattern;
                    let pattern = self.pattern_for_initializer(pattern, value.as_ref());
                    self.extend_local(declared, *remainder_scope);
                    let initializer = match (*initializer, value) {
                        (Some(id), Some(value)) => {
                            let value = self.matched(id, value, [&pattern], consumed);
                            Some(self.close_scope(*init_scope, value))
                        }
                        (_, value) => value,
                    };
                    let otherwise = else_block.map(|block| self.block(block));
                    statements.push(Statement::Let {
                        pattern,
                        initializer,
                        otherwise,
                    });
                }
            }
        }
        Block {
            statements,
            tail: thir[block].expr.map(|tail| Box::new(self.expr(tail))),
        }
    }
}
