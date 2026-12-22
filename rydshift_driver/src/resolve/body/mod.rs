//! One body: its locals, blocks, statements and patterns.

mod bindings;
mod bound_parts;
mod deref_patterns;
mod erased;
mod moves;
mod patterns;
pub(in crate::resolve) mod proofs;
mod temporaries;

use rustc_ast::ByRef;
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def_id::DefId;
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::middle::region;
use rustc_middle::thir::{BlockId, ExprId, ExprKind, LocalVarId, Pat, PatKind, StmtKind, Thir};
use rustc_middle::ty::{Ty, TyKind, TypingEnv, Unnormalized};
use rustc_span::{DesugaringKind, Span};
use rydshift_ir::body::{
    Block, Body, Local, LocalInitialization, LocalUsage, ObjectProofs, Statement,
};
use rydshift_ir::call::Proof;
use rydshift_ir::expression::{Expression, ExpressionKind, LoopSource};
use rydshift_ir::item::Param;
use rydshift_ir::places::keep_storage;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::CallerLocation;
use rydshift_ir::symbol::{LocalId, ScopeId, SpanId, TargetId};
use rydshift_ir::types::Type;

use super::Resolver;
use super::expr::pointers::{PointerUse, pointer_uses};
use super::for_loops::ForIterable;

pub struct BodyResolver<'r, 'tcx> {
    pub resolver: &'r Resolver<'tcx>,
    pub thir: &'r Thir<'tcx>,
    pub(super) typing_env: TypingEnv<'tcx>,
    pub(super) owner: DefId,
    /// Whether sites in this body inherit the function's caller location.
    pub(super) tracked: bool,
    /// How the place each dereference of a raw pointer reaches is used.
    pub(in crate::resolve) pointer_uses: FxHashMap<ExprId, PointerUse>,
    pub(super) locals: Vec<Local>,
    pub(super) local_ids: FxHashMap<LocalVarId, LocalId>,
    targets: FxHashMap<region::Scope, TargetId>,
    next_target: usize,
    /// The scopes a temporary of this body, or of a closure in it, is dropped at the end of.
    pub(super) temporary_scopes: FxHashMap<region::Scope, ScopeId>,
    /// The parts of enclosing locals that this closure body, or one it is in, took by value.
    pub(in crate::resolve) captured_places: Vec<CapturedPlace>,
    /// Each function value reified to a function pointer, whose shim reports the definition.
    pub(in crate::resolve) reified: FxHashSet<ExprId>,
    /// Each function value handed to the standard library's function, and the trait of the `Fn`
    /// family that function's bound calls it through.
    pub(in crate::resolve) std_called: FxHashMap<ExprId, FnTrait>,
    /// Each place an assignment writes, which stays the place it names.
    pub(in crate::resolve) assigned: FxHashSet<ExprId>,
    /// The trait objects the values of the closures in this body hold (`objects.rs`).
    pub(in crate::resolve) objects: Vec<ObjectProofs>,
    /// The proofs of the bounds of associated types generic over parameters of their own whose
    /// associated types the values of the closures in this body are of (`erased.rs`).
    pub(in crate::resolve) erased: Vec<Proof>,
    /// What each parameter of the item this body is written in stands for, where the item that
    /// reads it resolves it as its own (`types/computed.rs`).
    pub(in crate::resolve) given: Option<rustc_middle::ty::GenericArgsRef<'tcx>>,
    /// Where the place of each borrow of a part lies in it (`Body::placed_borrows`).
    pub(in crate::resolve) placed_borrows: Vec<rydshift_ir::body::PlacedBorrow>,
    /// The same of each borrow of a part of a generic place (`Body::handed_borrows`).
    pub(in crate::resolve) handed_borrows: Vec<rydshift_ir::body::HandedBorrow>,
    /// Where each part a pattern binds by reference lies (`Body::bound_parts`).
    pub(in crate::resolve) bound_parts: Vec<rydshift_ir::body::BoundPart>,
    /// What each call hands the program's members the code it calls reaches (`Body::framings`).
    pub(in crate::resolve) framings: Vec<rydshift_ir::body::Framing>,
    /// The spans of the borrows rustc promotes to a constant of their own, once a borrow of a
    /// temporary asks.
    promoted_spans: std::cell::OnceCell<FxHashSet<Span>>,
    /// The borrows of this body that are promoted (`Body::promoted_borrows`).
    pub(in crate::resolve) promoted_borrows: Vec<rydshift_ir::body::PromotedBorrow>,
    /// The indexes of arrays that are made of their slices (`note_sliced`), each with whether what
    /// borrows the element is a mutable borrow.
    pub(in crate::resolve) sliced_indexes: FxHashMap<ExprId, bool>,
    /// The same of each whose types are generic (`Body::handed_layouts`).
    pub(in crate::resolve) handed_layouts: Vec<(SpanId, rydshift_ir::body::HandedLayout)>,
    /// How the elements lie that each standard getter call gives references to
    /// (`Body::element_layouts`).
    pub(in crate::resolve) element_layouts: Vec<(
        rydshift_ir::symbol::SpanId,
        rydshift_ir::body::ElementLayout,
    )>,
    /// The operands of standard calls that hand a shared reference as a type parameter's value
    /// (`Body::generic_operands`).
    pub(in crate::resolve) generic_operands: Vec<(rydshift_ir::symbol::SpanId, Vec<usize>)>,
    /// What a call or an index records of those before the span id of its expression is made,
    /// which `claim_pending` keys by that id.
    pub(in crate::resolve) pending: crate::resolve::calls::element_layouts::Pending,
}

/// The trait of the `Fn` family a function value is called through.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::resolve) enum FnTrait {
    Fn,
    FnMut,
    FnOnce,
}

/// A part of a local, such as `root.0.1` or `(*root).0`, that a closure took by value into a
/// local of its own.
#[derive(Clone)]
pub(in crate::resolve) struct CapturedPlace {
    pub root: LocalVarId,
    pub steps: Vec<CaptureStep>,
    pub local: LocalId,
}

/// A step from a local to the part of it a closure took.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::resolve) enum CaptureStep {
    Field(usize),
    /// Into the box the value before it is.
    Deref,
}

impl<'r, 'tcx> BodyResolver<'r, 'tcx> {
    pub fn new(resolver: &'r Resolver<'tcx>, thir: &'r Thir<'tcx>, owner: DefId) -> Self {
        let tracked = resolver
            .tcx
            .body_codegen_attrs(owner)
            .flags
            .contains(CodegenFnAttrFlags::TRACK_CALLER);
        BodyResolver {
            resolver,
            thir,
            typing_env: TypingEnv::post_analysis(resolver.tcx, owner),
            owner,
            tracked,
            pointer_uses: pointer_uses(thir),
            locals: Vec::new(),
            local_ids: FxHashMap::default(),
            targets: FxHashMap::default(),
            next_target: 0,
            temporary_scopes: FxHashMap::default(),
            captured_places: Vec::new(),
            reified: FxHashSet::default(),
            std_called: FxHashMap::default(),
            assigned: FxHashSet::default(),
            objects: Vec::new(),
            erased: Vec::new(),
            given: None,
            placed_borrows: Vec::new(),
            handed_borrows: Vec::new(),
            bound_parts: Vec::new(),
            framings: Vec::new(),
            promoted_spans: std::cell::OnceCell::new(),
            promoted_borrows: Vec::new(),
            sliced_indexes: FxHashMap::default(),
            element_layouts: Vec::new(),
            handed_layouts: Vec::new(),
            generic_operands: Vec::new(),
            pending: crate::resolve::calls::element_layouts::Pending::default(),
        }
    }

    /// Whether the borrow at `span` is one rustc promotes to a constant, which lies in one static
    /// however often the borrow is made: the promoted bodies of the item and of the closures in it
    /// each have the span of the borrow they stand for.
    pub(in crate::resolve) fn promoted(&self, span: Span) -> bool {
        // Only a function's body has promoted constants of its own; a constant's is evaluated.
        self.promoted_spans
            .get_or_init(|| {
                let tcx = self.resolver.tcx;
                let Some(local) = self.owner.as_local() else {
                    return FxHashSet::default();
                };
                let root = tcx.typeck_root_def_id_local(local);
                if !matches!(
                    tcx.def_kind(root),
                    rustc_hir::def::DefKind::Fn | rustc_hir::def::DefKind::AssocFn
                ) {
                    return FxHashSet::default();
                }
                std::iter::once(root)
                    .chain(tcx.nested_bodies_within(root).iter())
                    .flat_map(|body| tcx.promoted_mir(body.to_def_id()).iter())
                    .map(|promoted| promoted.span)
                    .collect()
            })
            .contains(&span)
    }

    pub(super) fn caller(&self, span: Span) -> CallerLocation {
        if self.tracked {
            CallerLocation::Inherited
        } else {
            CallerLocation::At(self.resolver.caller_location(span))
        }
    }

    pub fn finish(self, params: &[Param], value: Expression) -> Body {
        self.finish_reaching(params, value, &[])
    }

    /// The body, whose locals `reached`, expressions the translation writes beside its value,
    /// read and move as well.
    pub fn finish_reaching(
        mut self,
        params: &[Param],
        mut value: Expression,
        reached: &[&Expression],
    ) -> Body {
        keep_storage(&mut value, &mut self.locals);
        let mut moves = moves::record_local_usage(params, &value, &mut self.locals);
        for expression in reached {
            let more = moves::record_local_usage(&[], expression, &mut self.locals);
            moves.unsupported.extend(more.unsupported);
            moves.partial.extend(more.partial);
        }
        let objects = self.object_proofs();
        let erased = self.erased_proofs();
        Body {
            locals: self.locals,
            unsupported_moves: moves.unsupported,
            partial_moves: moves.partial,
            value,
            objects,
            erased,
            placed_borrows: self.placed_borrows,
            handed_borrows: self.handed_borrows,
            bound_parts: self.bound_parts,
            framings: self.framings,
            promoted_borrows: self.promoted_borrows,
            element_layouts: self.element_layouts,
            handed_layouts: self.handed_layouts,
            generic_operands: self.generic_operands,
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
                storage: None,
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
            params.push(self.binder(param.pat.as_deref(), ty, span, "parameter"));
        }
        params
    }

    /// The local a parameter or a loop's item is bound to, and the pattern that takes it apart
    /// when the pattern is more than a name: the local is then one of its own, called
    /// `synthetic`.
    fn binder(
        &mut self,
        pattern: Option<&Pat<'tcx>>,
        ty: Type,
        span: Span,
        synthetic: &str,
    ) -> Param {
        let (local, pattern) = match pattern.map(|pattern| &pattern.kind) {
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
                let local = self.declare(None, synthetic, ty.clone(), false, span);
                let resolved = pattern.map(|pattern| self.pattern(pattern));
                if let Some(pattern) = pattern {
                    self.record_taken_parts(pattern);
                }
                (local, resolved)
            }
        };
        Param {
            local,
            ty,
            span: self.resolver.span(span),
            pattern,
        }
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
                    let pattern = self.pattern(pattern);
                    if let Some(initializer) = initializer {
                        self.record_bound_parts(declared, *initializer);
                    }
                    self.extend_local(declared, *remainder_scope);
                    let initializer = match (*initializer, value) {
                        (Some(id), Some(value)) => {
                            let value = self.matched(id, value, [&pattern], consumed);
                            let value = if consumed {
                                value
                            } else {
                                let scope = self.drop_scope(*remainder_scope);
                                self.held_at(id, value, scope)
                            };
                            Some(self.close_scope(*init_scope, value))
                        }
                        (_, value) => value,
                    };
                    let otherwise = else_block.map(|block| self.block(block));
                    statements.push(Statement::Let {
                        pattern,
                        initializer: initializer.map(Box::new),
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
