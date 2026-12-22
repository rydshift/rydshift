//! Expression analysis helpers.

use rustc_hir::Mutability;
use rustc_hir::def::{CtorOf, DefKind};
use rustc_hir::def_id::DefId;
use rustc_middle::mir::BinOp;
use rustc_middle::thir::{AdtExprBase, ArmId, ExprId, ExprKind, Thir};
use rustc_middle::ty::{Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::{Call, Proof};
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::{ClosureKind, Expression, ExpressionKind, Literal};
use rydshift_ir::item::Param;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::operator::Overflow;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::translation::Bounds;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::paths::{std_key, std_path};
use super::aggregate::made_by_call;

pub(in crate::resolve) fn binary_op(op: BinOp) -> Option<BinaryOp> {
    Some(match op {
        BinOp::Add | BinOp::AddUnchecked => BinaryOp::Add,
        BinOp::Sub | BinOp::SubUnchecked => BinaryOp::Sub,
        BinOp::Mul | BinOp::MulUnchecked => BinaryOp::Mul,
        BinOp::Div => BinaryOp::Div,
        BinOp::Rem => BinaryOp::Rem,
        BinOp::BitAnd => BinaryOp::BitAnd,
        BinOp::BitOr => BinaryOp::BitOr,
        BinOp::BitXor => BinaryOp::BitXor,
        BinOp::Shl | BinOp::ShlUnchecked => BinaryOp::Shl,
        BinOp::Shr | BinOp::ShrUnchecked => BinaryOp::Shr,
        BinOp::Eq => BinaryOp::Eq,
        BinOp::Ne => BinaryOp::Ne,
        BinOp::Lt => BinaryOp::Lt,
        BinOp::Le => BinaryOp::Le,
        BinOp::Gt => BinaryOp::Gt,
        BinOp::Ge => BinaryOp::Ge,
        BinOp::AddWithOverflow
        | BinOp::SubWithOverflow
        | BinOp::MulWithOverflow
        | BinOp::Cmp
        | BinOp::Offset => return None,
    })
}

pub(super) fn index_expression(
    body: &mut BodyResolver<'_, '_>,
    id: ExprId,
    (lhs, index): (ExprId, ExprId),
    span: Span,
) -> ExpressionKind {
    let caller = (body.resolver.decided_for(body.owner.expect_local()).bounds == Bounds::Checked
        && built_in_index(body, body.thir[lhs].ty))
    .then(|| body.caller(span));
    let sliced = body.sliced_indexes.get(&id).copied();
    let indexed = match body.thir[lhs].ty.kind() {
        TyKind::Array(element, _) if sliced.is_some() => Ty::new_slice(body.resolver.tcx, *element),
        _ => body.thir[lhs].ty,
    };
    let proof = body.prove(
        StdTrait::Index,
        indexed,
        &[body.thir[index].ty],
        body.thir[lhs].span,
    );
    let mutable = body.try_prove(
        StdTrait::IndexMut,
        indexed,
        &[body.thir[index].ty],
        body.thir[lhs].span,
    );
    body.record_indexed_layout(lhs, index, sliced.is_some());
    let base = match sliced {
        Some(mutable) => body.array_sliced(lhs, indexed, mutable),
        None => body.place_operand(lhs),
    };
    let index = body.expr(index);
    ExpressionKind::Index {
        base: Box::new(base),
        index: Box::new(index),
        proof: Box::new(proof),
        mutable: mutable.map(Box::new),
        caller,
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The place `array` as the slice `slice` of all its elements, `*(&array as &[T])`.
    fn array_sliced(&mut self, array: ExprId, slice: Ty<'tcx>, mutable: bool) -> Expression {
        let tcx = self.resolver.tcx;
        let (ty, span) = (self.thir[array].ty, self.thir[array].span);
        let mutability = if mutable {
            Mutability::Mut
        } else {
            Mutability::Not
        };
        let reference = |referred| Ty::new_ref(tcx, tcx.lifetimes.re_erased, referred, mutability);
        let borrowed = Expression {
            kind: ExpressionKind::Borrow {
                mutable,
                place: Box::new(self.place_operand(array)),
            },
            ty: self.ty(reference(ty), span),
            span: self.resolver.span(span),
        };
        self.record_borrowed_part(array, borrowed.span, span);
        let sliced = Expression {
            ty: self.ty(reference(slice), span),
            span: borrowed.span,
            kind: ExpressionKind::Coerce {
                kind: CoercionKind::Unsize,
                operand: Box::new(borrowed),
            },
        };
        Expression {
            ty: self.ty(slice, span),
            span: sliced.span,
            kind: ExpressionKind::Deref(Box::new(sliced)),
        }
    }
}

pub(super) fn binary_panics(op: BinaryOp, ty: Ty<'_>, overflow: Overflow) -> bool {
    if !matches!(ty.kind(), TyKind::Int(_) | TyKind::Uint(_)) {
        return false;
    }
    match op {
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Shl | BinaryOp::Shr => {
            overflow.checks()
        }
        BinaryOp::Div | BinaryOp::Rem => overflow != Overflow::Unchecked,
        BinaryOp::BitAnd
        | BinaryOp::BitOr
        | BinaryOp::BitXor
        | BinaryOp::Eq
        | BinaryOp::Ne
        | BinaryOp::Lt
        | BinaryOp::Le
        | BinaryOp::Gt
        | BinaryOp::Ge => false,
    }
}

fn built_in_index(body: &BodyResolver<'_, '_>, ty: Ty<'_>) -> bool {
    match ty.peel_refs().kind() {
        TyKind::Array(..) | TyKind::Slice(_) | TyKind::Str => true,
        TyKind::Adt(adt, _) => !body.resolver.is_user(adt.did()),
        TyKind::Bool
        | TyKind::Char
        | TyKind::Int(_)
        | TyKind::Uint(_)
        | TyKind::Float(_)
        | TyKind::Pat(..)
        | TyKind::Foreign(_)
        | TyKind::RawPtr(..)
        | TyKind::Ref(..)
        | TyKind::FnDef(..)
        | TyKind::FnPtr(..)
        | TyKind::UnsafeBinder(_)
        | TyKind::Dynamic(..)
        | TyKind::Closure(..)
        | TyKind::CoroutineClosure(..)
        | TyKind::Coroutine(..)
        | TyKind::CoroutineWitness(..)
        | TyKind::Never
        | TyKind::Tuple(_)
        | TyKind::Alias(..)
        | TyKind::Param(_)
        | TyKind::Bound(..)
        | TyKind::Placeholder(_)
        | TyKind::Infer(_)
        | TyKind::Error(_) => false,
    }
}

/// A struct update's base, the fields copied from it, and their `Copy` bound proofs.
pub(super) struct UpdateBase {
    pub base: Option<Box<Expression>>,
    pub copied_fields: Vec<usize>,
    pub bound_parts: Vec<Proof>,
}

pub(super) fn adt_base<'tcx>(
    body: &mut BodyResolver<'_, 'tcx>,
    base: &AdtExprBase<'tcx>,
) -> Result<UpdateBase, ()> {
    match base {
        AdtExprBase::Base(update) => {
            let span = body.thir[update.base].span;
            let mut copied_fields = Vec::new();
            let mut bound_parts = Vec::new();
            for (index, field_ty) in update.field_types.iter().enumerate() {
                if !body.type_is_copy(*field_ty) {
                    continue;
                }
                body.extend_copy_bound_parts(*field_ty, span, &mut bound_parts);
                copied_fields.push(index);
            }
            Ok(UpdateBase {
                base: Some(Box::new(body.expr(update.base))),
                copied_fields,
                bound_parts,
            })
        }
        AdtExprBase::None => Ok(UpdateBase {
            base: None,
            copied_fields: Vec::new(),
            bound_parts: Vec::new(),
        }),
        AdtExprBase::DefaultFields(_) => Err(()),
    }
}

/// Whether `ty` is a trait object or holds one: behind a reference or a raw pointer, or in a type
/// argument.
pub(super) fn contains_dynamic(ty: rustc_middle::ty::Ty<'_>) -> bool {
    match ty.kind() {
        TyKind::Dynamic(..) => true,
        TyKind::Ref(_, pointee, _) | TyKind::RawPtr(pointee, _) => contains_dynamic(*pointee),
        TyKind::Adt(_, arguments) => arguments.types().any(contains_dynamic),
        _ => false,
    }
}

/// Whether `ty` is a trait object, or a reference that leads to one.
pub(super) fn dynamic_behind_references(ty: rustc_middle::ty::Ty<'_>) -> bool {
    match ty.kind() {
        TyKind::Dynamic(..) => true,
        TyKind::Ref(_, pointee, _) => dynamic_behind_references(*pointee),
        _ => false,
    }
}

/// What the `from_residual` of a `?` makes: the type of what the function or block it returns
/// from gives.
pub(super) fn residual_type<'tcx>(thir: &Thir<'tcx>, arms: &[ArmId]) -> Option<Ty<'tcx>> {
    fn find_call<'tcx>(thir: &Thir<'tcx>, id: ExprId) -> Option<Ty<'tcx>> {
        match &thir[id].kind {
            ExprKind::Scope { value, .. }
            | ExprKind::NeverToAny { source: value }
            | ExprKind::Return { value: Some(value) } => find_call(thir, *value),
            ExprKind::Call { .. } => Some(thir[id].ty),
            _ => None,
        }
    }
    arms.iter().find_map(|arm| find_call(thir, thir[*arm].body))
}

/// How a constructor of the standard library named as a function makes its value.
enum Made {
    Adt(StdConstructor),
    Call(StdItem),
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// A constructor of the standard library named as a function, `Some` in `map(Some)` or
    /// `Wrapping` in `map(Wrapping)`: a closure that takes the fields and constructs the value.
    pub(in crate::resolve) fn constructor_function(
        &mut self,
        constructor: DefId,
        function: Ty<'tcx>,
        span: Span,
    ) -> Option<ExpressionKind> {
        let tcx = self.resolver.tcx;
        let DefKind::Ctor(of, _) = tcx.def_kind(constructor) else {
            return None;
        };
        let made = match of {
            CtorOf::Variant => {
                let path = std_key(tcx, constructor);
                let (owner, variant) = path.rsplit_once("::")?;
                Made::Adt(StdConstructor::parse(StdType::parse(owner)?, variant)?)
            }
            // A struct's constructor is keyed as the struct, which is found by its own path.
            CtorOf::Struct => Made::Call(made_by_call(StdType::parse(&std_path(
                tcx,
                tcx.parent(constructor),
            ))?)?),
        };
        let signature = self
            .resolver
            .tcx
            .instantiate_bound_regions_with_erased(function.fn_sig(self.resolver.tcx));
        let output = self.ty(signature.output(), span);
        let mut params = Vec::new();
        let mut fields = Vec::new();
        for input in signature.inputs() {
            let ty = self.ty(*input, span);
            let local = self.declare(None, "value", ty.clone(), false, span);
            let span = self.resolver.span(span);
            params.push(Param {
                local,
                ty: ty.clone(),
                span,
                pattern: None,
            });
            fields.push(Expression {
                kind: ExpressionKind::Local(local),
                ty,
                span,
            });
        }
        Some(ExpressionKind::Closure {
            kind: ClosureKind::Function,
            params,
            body: Box::new(Expression {
                kind: match made {
                    Made::Adt(constructor) => ExpressionKind::StdAdt {
                        constructor,
                        fields,
                    },
                    Made::Call(item) => ExpressionKind::Call {
                        call: Call::std(item),
                        arguments: fields,
                    },
                },
                ty: output,
                span: self.resolver.span(span),
            }),
            captures: Vec::new(),
            lent: Vec::new(),
            borrowed: Vec::new(),
            clone: None,
        })
    }

    pub fn unresolved(&mut self, id: ExprId, what: &str) -> Expression {
        let span = self.thir[id].span;
        self.resolver
            .error(span, format!("rydshift: {what} is not supported"));
        Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty: Type::Never,
            span: self.resolver.span(span),
        }
    }
}
