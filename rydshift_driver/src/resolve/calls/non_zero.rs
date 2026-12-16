//! `NonZero`, which a back end holds as the integer it holds. The conversions between a
//! `NonZero` and its integer are the integer's own: `From` and `Into` give the integer as it is,
//! and `TryFrom` and `TryInto` check that it is not zero. The operators the standard library
//! implements for it, and its constants, are the integer's, applied to what each `NonZero` holds.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::body::{Block, Statement};
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind, PlaceStep};
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::non_zero::{NonZeroFunction, held_integer};
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};
use rydshift_ir::types::{IntType, Type};

use super::super::body::BodyResolver;
use super::super::paths::std_path;
use super::site::{CallOperands, CallSite};

/// Which way a conversion goes between the trait's `Self` and its argument.
enum Direction {
    /// `From` and `TryFrom`: from the argument to `Self`.
    IntoSelf,
    /// `Into` and `TryInto`: from `Self` to the argument.
    OutOfSelf,
}

/// An operator the standard library implements for `NonZero` as the integer's own, applied to
/// what each `NonZero` holds.
#[derive(Clone, Copy)]
pub(super) enum NonZeroOperation {
    /// `lhs | rhs` of a `NonZero` and a `NonZero` or an integer, either way round: a `NonZero` of
    /// the integers' `|`, which is never zero.
    BitOr,
    /// `lhs / rhs` or `lhs % rhs` of an unsigned integer by a `NonZero` of it: the integers',
    /// which never divides by zero.
    Divided(BinaryOp),
    /// `-value` of a signed `NonZero`, or of a reference to one, which negates what it refers to:
    /// a `NonZero` of the integer's negation, which overflows as the integer's does in the crate
    /// the call is compiled in.
    Negated,
    /// `place |= rhs` of a `NonZero`, or `place /= rhs` or `place %= rhs` of an unsigned integer
    /// by a `NonZero`: the integers' compound assignment.
    Assigned(BinaryOp),
}

/// A call of `function` of `NonZero`'s, handed `arguments`.
pub(super) fn non_zero_function(
    function: NonZeroFunction,
    arguments: Vec<Expression>,
) -> ExpressionKind {
    ExpressionKind::Call {
        call: Call {
            item: CallItem::Std(StdItem::Num(NumFunction::NonZero(function))),
            type_arguments: Vec::new(),
            selected_self_ty: None,
            const_arguments: Vec::new(),
            proofs: Vec::new(),
            layouts: None,
            caller: None,
            site: None,
            provided: None,
        },
        arguments,
    }
}

/// The function of `NonZero`'s that `op`, a division of the unsigned integer `ty` by a `NonZero`
/// of it, is: none for any other operator.
fn division(op: BinaryOp, ty: &Type) -> Option<NonZeroFunction> {
    let Type::Int(int) = ty else {
        return None;
    };
    match op {
        BinaryOp::Div => Some(NonZeroFunction::Quotient(*int)),
        BinaryOp::Rem => Some(NonZeroFunction::Remainder(*int)),
        BinaryOp::Add
        | BinaryOp::Sub
        | BinaryOp::Mul
        | BinaryOp::BitAnd
        | BinaryOp::BitOr
        | BinaryOp::BitXor
        | BinaryOp::Shl
        | BinaryOp::Shr
        | BinaryOp::Eq
        | BinaryOp::Ne
        | BinaryOp::Lt
        | BinaryOp::Le
        | BinaryOp::Gt
        | BinaryOp::Ge => None,
    }
}

/// Where the negation of a `NonZero` of the signed integer `ty` overflows: in the integer's `Neg`,
/// called from `NonZero`'s impl, whose location is its own for each integer.
fn negation_site(ty: &Type) -> Option<LibrarySite> {
    let Type::Int(int) = ty else {
        return None;
    };
    match int {
        IntType::I8 => Some(LibrarySite::NonZeroNegI8Overflow),
        IntType::I16 => Some(LibrarySite::NonZeroNegI16Overflow),
        IntType::I32 => Some(LibrarySite::NonZeroNegI32Overflow),
        IntType::I64 => Some(LibrarySite::NonZeroNegI64Overflow),
        IntType::I128 => Some(LibrarySite::NonZeroNegI128Overflow),
        IntType::Isize => Some(LibrarySite::NonZeroNegIsizeOverflow),
        IntType::U8
        | IntType::U16
        | IntType::U32
        | IntType::U64
        | IntType::U128
        | IntType::Usize => None,
    }
}

/// `value` as the integer it holds where it is a `NonZero`, and as it is otherwise.
fn as_integer(value: Expression) -> Expression {
    match held_integer(&value.ty).cloned() {
        Some(integer) => Expression {
            span: value.span,
            ty: integer,
            kind: non_zero_function(NonZeroFunction::Get, vec![value]),
        },
        None => value,
    }
}

/// What `value` refers to where it is a reference, and `value` itself otherwise.
fn referred(value: Expression) -> Expression {
    match &value.ty {
        Type::Reference { pointee, .. } => Expression {
            span: value.span,
            ty: (**pointee).clone(),
            kind: ExpressionKind::Deref(Box::new(value)),
        },
        _ => value,
    }
}

/// Whether evaluating `place` does nothing and cannot panic: a local, or a field of one or what
/// a reference or a box in one holds. Rust evaluates the place of an operator's compound
/// assignment before its operand and a primitive's after, which only such a place cannot tell.
fn settled(place: &Expression) -> bool {
    match place.place_step() {
        Some(PlaceStep::Local(_)) => true,
        Some(PlaceStep::Field(base) | PlaceStep::Deref(base) | PlaceStep::Copy(base)) => {
            settled(base)
        }
        Some(PlaceStep::StdField(_) | PlaceStep::Index { .. }) | None => false,
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The function of `NonZero` a call of `method` at `generic_args` is, where it converts
    /// between a `NonZero` and the integer it holds.
    pub(super) fn non_zero_conversion(
        &self,
        method: StdTraitMethodName,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<NonZeroFunction> {
        let (direction, checked) = match method {
            StdTraitMethodName::From => (Direction::IntoSelf, false),
            StdTraitMethodName::TryFrom => (Direction::IntoSelf, true),
            StdTraitMethodName::Into => (Direction::OutOfSelf, false),
            StdTraitMethodName::TryInto => (Direction::OutOfSelf, true),
            StdTraitMethodName::Deref
            | StdTraitMethodName::DerefMut
            | StdTraitMethodName::IndexMut
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::CloneInto
            | StdTraitMethodName::Sum
            | StdTraitMethodName::Product
            | StdTraitMethodName::Extend
            | StdTraitMethodName::ExtendOne
            | StdTraitMethodName::ExtendReserve
            | StdTraitMethodName::TypeId
            | StdTraitMethodName::Source
            | StdTraitMethodName::Description
            | StdTraitMethodName::Cause
            | StdTraitMethodName::Hasher(_)
            | StdTraitMethodName::RangeBounds(_)
            | StdTraitMethodName::Report
            | StdTraitMethodName::Wake(_)
            | StdTraitMethodName::Descriptor(_)
            | StdTraitMethodName::BuildHasher
            | StdTraitMethodName::HashOne => return None,
            StdTraitMethodName::Write(_)
            | StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_) => return None,
        };
        let mut types = generic_args.types();
        let (implementer, argument) = (types.next()?, types.next()?);
        let (source, target) = match direction {
            Direction::IntoSelf => (argument, implementer),
            Direction::OutOfSelf => (implementer, argument),
        };
        if checked {
            (self.non_zero_integer(target) == Some(source)).then_some(NonZeroFunction::TryFrom)
        } else {
            (self.non_zero_integer(source) == Some(target)).then_some(NonZeroFunction::Get)
        }
    }

    /// The integer `ty` holds, where it is a `NonZero` of one.
    fn non_zero_integer(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        if StdType::parse(&std_path(self.resolver.tcx, adt.did())) != Some(StdType::NonZero) {
            return None;
        }
        arguments.types().next().filter(|held| held.is_integral())
    }

    /// The operator a call of `item` at `generic_args` is, where it is one the standard library
    /// implements for a `NonZero` as its integer's.
    pub(super) fn non_zero_operation(
        &self,
        item: StdItem,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<NonZeroOperation> {
        let StdItem::Ops(function) = item else {
            return None;
        };
        let mut types = generic_args.types();
        let receiver = types.next()?;
        let operand = types.next();
        // `|` of a `NonZero` and a `NonZero` of its integer or the integer, either way round.
        let ored = |held: Ty<'tcx>, other: Ty<'tcx>| {
            other == held || self.non_zero_integer(other) == Some(held)
        };
        let unsigned = matches!(receiver.kind(), TyKind::Uint(_));
        let divides = operand.and_then(|operand| self.non_zero_integer(operand)) == Some(receiver);
        if let OpsFunction::Binary(BinaryOp::BitOr) = function
            && let Some(operand) = operand
        {
            let implemented = match self.non_zero_integer(receiver) {
                Some(held) => ored(held, operand),
                None => self.non_zero_integer(operand) == Some(receiver),
            };
            return implemented.then_some(NonZeroOperation::BitOr);
        }
        if let OpsFunction::Assign(BinaryOp::BitOr) = function
            && let (Some(held), Some(operand)) = (self.non_zero_integer(receiver), operand)
        {
            return ored(held, operand).then_some(NonZeroOperation::Assigned(BinaryOp::BitOr));
        }
        if let OpsFunction::Binary(op @ (BinaryOp::Div | BinaryOp::Rem)) = function {
            return (unsigned && divides).then_some(NonZeroOperation::Divided(op));
        }
        if let OpsFunction::Assign(op @ (BinaryOp::Div | BinaryOp::Rem)) = function {
            return (unsigned && divides).then_some(NonZeroOperation::Assigned(op));
        }
        if let OpsFunction::Unary(UnaryOp::Neg) = function {
            let negated = match receiver.kind() {
                TyKind::Ref(_, referent, _) => *referent,
                _ => receiver,
            };
            return self
                .non_zero_integer(negated)
                .filter(|held| matches!(held.kind(), TyKind::Int(_)))
                .map(|_| NonZeroOperation::Negated);
        }
        None
    }

    /// The call of `def_id` at `generic_args` made at `site` with `operands`, which is
    /// `operation`: the integers' operator of what each `NonZero` holds, of which a `NonZero` is
    /// made where the call gives one.
    pub(super) fn non_zero_operated(
        &mut self,
        operation: NonZeroOperation,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> Expression {
        let span = site.span;
        let at = self.resolver.span(span);
        let output = self.ty(site.output, span);
        let mut values = self
            .std_arguments(def_id, generic_args, site, operands)
            .into_iter();
        let (first, second) = (values.next(), values.next());
        let kind = match (operation, first, second) {
            (NonZeroOperation::BitOr, Some(lhs), Some(rhs)) => {
                let Some(integer) = held_integer(&output).cloned() else {
                    self.resolver
                        .error(span, "rydshift: a `NonZero` without the integer it holds");
                    return self.unsupported_value(site);
                };
                let ored = Expression {
                    span: at,
                    ty: integer,
                    kind: ExpressionKind::Binary {
                        op: BinaryOp::BitOr,
                        lhs: Box::new(as_integer(lhs)),
                        rhs: Box::new(as_integer(rhs)),
                        proof: None,
                        caller: None,
                    },
                };
                non_zero_function(NonZeroFunction::Proven, vec![ored])
            }
            (NonZeroOperation::Divided(op), Some(lhs), Some(rhs)) => {
                let Some(function) = division(op, &output) else {
                    self.resolver.error(
                        span,
                        "rydshift: a division by a `NonZero` of no unsigned integer",
                    );
                    return self.unsupported_value(site);
                };
                non_zero_function(function, vec![lhs, as_integer(rhs)])
            }
            (NonZeroOperation::Negated, Some(value), None) => {
                let Some(integer) = held_integer(&output).cloned() else {
                    self.resolver
                        .error(span, "rydshift: a `NonZero` without the integer it holds");
                    return self.unsupported_value(site);
                };
                let Some(overflow) = negation_site(&integer) else {
                    self.resolver.error(
                        span,
                        "rydshift: the negation of a `NonZero` of no signed integer",
                    );
                    return self.unsupported_value(site);
                };
                let negated = Expression {
                    span: at,
                    ty: integer,
                    kind: ExpressionKind::Unary {
                        op: UnaryOp::Neg,
                        operand: Box::new(as_integer(referred(value))),
                        caller: Some(CallerLocation::Std(StdPanicSite::Library(overflow))),
                    },
                };
                non_zero_function(NonZeroFunction::Proven, vec![negated])
            }
            (NonZeroOperation::Assigned(op), Some(target), Some(value)) => {
                let ExpressionKind::Borrow {
                    mutable: true,
                    place,
                } = &target.kind
                else {
                    // Rust reborrows the place it assigns, so the target is always a borrow of it.
                    self.resolver.error(
                        site.span,
                        "rydshift: a compound assignment by an operator of `NonZero` without the place it assigns",
                    );
                    return self.unsupported_value(site);
                };
                // Rust evaluates the place of an operator's compound assignment before its
                // operand, and a primitive's after, so a place evaluating more than a local's
                // parts is borrowed first and assigned through the borrow.
                let (borrowed, place) = if settled(place) {
                    (None, (**place).clone())
                } else {
                    let local = self.declare(None, "assigned", target.ty.clone(), false, site.span);
                    let referred = Expression {
                        span: at,
                        ty: place.ty.clone(),
                        kind: ExpressionKind::Deref(Box::new(Expression {
                            span: at,
                            ty: target.ty.clone(),
                            kind: ExpressionKind::Local(local),
                        })),
                    };
                    let borrow = Statement::Let {
                        pattern: Pattern::Binding {
                            local,
                            read: BindingRead::Move,
                        },
                        initializer: Some(Box::new(target)),
                        otherwise: None,
                    };
                    (Some(borrow), referred)
                };
                // The place a `NonZero` is is its integer's, which the integers' operator writes.
                let place = match held_integer(&place.ty).cloned() {
                    Some(integer) => Expression {
                        ty: integer,
                        ..place
                    },
                    None => place,
                };
                // A division assigns the quotient Rust's impl computes unchecked.
                let assigned = match division(op, &place.ty) {
                    Some(function) => {
                        let divided = Expression {
                            span: at,
                            ty: place.ty.clone(),
                            kind: non_zero_function(
                                function,
                                vec![place.clone(), as_integer(value)],
                            ),
                        };
                        ExpressionKind::Assign {
                            target: Box::new(place),
                            value: Box::new(divided),
                        }
                    }
                    None => ExpressionKind::AssignOp {
                        op,
                        target: Box::new(place),
                        value: Box::new(as_integer(value)),
                        caller: None,
                    },
                };
                match borrowed {
                    Some(borrow) => ExpressionKind::Block(Block {
                        statements: vec![borrow],
                        tail: Some(Box::new(Expression {
                            kind: assigned,
                            ty: output.clone(),
                            span: at,
                        })),
                    }),
                    None => assigned,
                }
            }
            (
                NonZeroOperation::BitOr
                | NonZeroOperation::Divided(_)
                | NonZeroOperation::Negated
                | NonZeroOperation::Assigned(_),
                _,
                _,
            ) => {
                self.resolver
                    .error(span, "rydshift: operator call without its operand");
                return self.unsupported_value(site);
            }
        };
        Expression {
            kind,
            ty: output,
            span: at,
        }
    }

    /// The value of the standard library's constant `def_id` at `args`, of the type `ty`, where
    /// `ty` is a `NonZero`: its integer, evaluated, which a `NonZero` is held as.
    pub(in crate::resolve) fn non_zero_constant(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
        ty: Ty<'tcx>,
        span: Span,
    ) -> Option<ExpressionKind> {
        let held = self.non_zero_integer(ty)?;
        let literal = self.evaluated_scalar(def_id, args, held, span)?;
        let value = Expression {
            kind: ExpressionKind::Literal(literal),
            ty: self.ty(held, span),
            span: self.resolver.span(span),
        };
        Some(non_zero_function(NonZeroFunction::Proven, vec![value]))
    }
}
