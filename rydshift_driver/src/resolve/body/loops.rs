//! The loops and labelled blocks of a body, and what a `break` names them by.

use rustc_middle::middle::region;
use rustc_middle::thir::{BlockId, ExprId, ExprKind, Pat};
use rustc_middle::ty::{TyKind, Unnormalized};
use rustc_span::DesugaringKind;
use rydshift_ir::expression::{Expression, ExpressionKind, LoopSource};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, TargetId};
use rydshift_ir::types::Type;

use super::super::for_loops::ForIterable;
use super::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub fn break_target(&self, scope: region::Scope) -> Option<TargetId> {
        self.targets.get(&scope).copied()
    }

    fn new_target(&mut self) -> TargetId {
        let id = TargetId(self.next_target);
        self.next_target = self.next_target.saturating_add(1);
        id
    }

    /// The `loop` `looped`, which a `break` names by `scope` where it has one. One rustc wrote
    /// for an `.await` says so.
    pub fn loop_expression(
        &mut self,
        scope: Option<region::Scope>,
        looped: ExprId,
    ) -> ExpressionKind {
        let ExprKind::Loop { body } = self.thir[looped].kind else {
            return self.unresolved(looped, "a loop").kind;
        };
        let source = match self.thir[looped].span.desugaring_kind() {
            Some(DesugaringKind::Await) => LoopSource::Await,
            _ => LoopSource::Loop,
        };
        let id = self.new_target();
        if let Some(scope) = scope {
            self.targets.insert(scope, id);
        }
        let body = Box::new(self.expr(body));
        if let Some(scope) = scope {
            self.targets.remove(&scope);
        }
        ExpressionKind::Loop { id, body, source }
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
        // other iterator, borrowed or boxed, is made by its own `into_iter` and yields through
        // its own `next`. An opaque type is the iterator it hides.
        let written = self.thir[iterable.iterator].ty;
        let iterator_ty = self
            .resolver
            .tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(written))
            .unwrap_or(written);
        let span = self.thir[iterable.iterator].span;
        let mut stepped = iterator_ty.peel_refs();
        while let Some(held) = stepped.boxed_ty() {
            stepped = held.peel_refs();
        }
        let own = match stepped.kind() {
            TyKind::Adt(adt, _) => self.resolver.is_user(adt.did()),
            TyKind::Param(_) | TyKind::Alias(..) => true,
            _ => false,
        };
        // So is a standard iterator whose impl of `Iterator` a bound of the item proves.
        let collection = self.thir[iterable.collection].ty;
        let (iterable, iterator) = if own || self.bound_iterated(iterator_ty, span) {
            (
                self.expr(iterable.iterator),
                Some(self.prove(StdTrait::Iterator, iterator_ty, &[], span)),
            )
        } else {
            (self.expr(iterable.collection), None)
        };
        let iterable = Box::new(iterable);
        let ty = self.ty(pattern.ty, pattern.span);
        let item = Box::new(self.binder(Some(pattern), ty, pattern.span, "item"));
        let body = Box::new(self.expr(body));
        // A loop over a borrowed row of elements lends each where it lies, by the layout found
        // at the loop.
        if iterator.is_none() {
            self.record_looped_layout(collection, span);
        }
        if let Some(scope) = scope {
            self.targets.remove(&scope);
        }
        ExpressionKind::For {
            id,
            item,
            iterable,
            body,
            iterator: iterator.map(Box::new),
        }
    }
}
