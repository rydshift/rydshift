//! Records of the operator traits for the types the runtime has a namespace for.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::operator::{BinaryOp, Overflow, UnaryOp};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::{FloatType, IntType, Ty, Type, Tys};

use super::super::super::TsCodegen;
use super::super::super::format::StdCall;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::collection::CollectionMethod;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::iterator::IterMethod;
use super::super::super::runtime::javascript::ReferenceField;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use super::super::super::runtime::types::RuntimeType;
use crate::calls::std_trait_items::from_iterator_item;
use crate::decisions::Single;

/// How the integer an operator works on is held: as itself, or as a `Wrapping` or a `Saturating`
/// of it, whose operators are the integer's wrapping and saturating functions.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Plain,
    Wrapping,
    Saturating,
}

/// The function of an integer's namespace that `op` is in a crate without overflow checks,
/// where the operators of the standard library wrap; none where it is the same either way.
fn wrapping_function(op: BinaryOp) -> Option<IntMethod> {
    let wrapping = IntMethod::of_operator(op, Overflow::Wrapping)?;
    (Some(wrapping) != IntMethod::of_operator(op, Overflow::Checked)).then_some(wrapping)
}

/// The function of the integer's namespace that a wrapper's `op` is: `Wrapping`'s wraps, and
/// `Saturating`'s saturates but for its `%`. None where it is the integer's own operator, as each
/// bit operator is.
const fn wrapper_function(held: Held, op: BinaryOp) -> Option<IntMethod> {
    match (held, op) {
        (Held::Wrapping, BinaryOp::Add) => Some(IntMethod::WrappingAdd),
        (Held::Wrapping, BinaryOp::Sub) => Some(IntMethod::WrappingSub),
        (Held::Wrapping, BinaryOp::Mul) => Some(IntMethod::WrappingMul),
        (Held::Wrapping, BinaryOp::Div) => Some(IntMethod::WrappingDiv),
        (Held::Wrapping, BinaryOp::Rem) => Some(IntMethod::WrappingRem),
        (Held::Wrapping, BinaryOp::Shl) => Some(IntMethod::WrappingShl),
        (Held::Wrapping, BinaryOp::Shr) => Some(IntMethod::WrappingShr),
        (Held::Saturating, BinaryOp::Add) => Some(IntMethod::SaturatingAdd),
        (Held::Saturating, BinaryOp::Sub) => Some(IntMethod::SaturatingSub),
        (Held::Saturating, BinaryOp::Mul) => Some(IntMethod::SaturatingMul),
        (Held::Saturating, BinaryOp::Div) => Some(IntMethod::SaturatingDiv),
        (Held::Plain, _)
        | (
            Held::Wrapping | Held::Saturating,
            BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge,
        ) => None,
    }
}

/// The function of the integer's namespace a wrapper's `op` calls inside the library, and the
/// library's site its panic is reported at: `Wrapping`'s division and remainder, and
/// `Saturating`'s.
fn wrapper_site(held: Held, op: BinaryOp) -> Option<(IntMethod, LibrarySite)> {
    match (held, op) {
        (Held::Wrapping, BinaryOp::Div) => Some((IntMethod::WrappingDiv, LibrarySite::WrappingDiv)),
        (Held::Wrapping, BinaryOp::Rem) => Some((IntMethod::WrappingRem, LibrarySite::WrappingRem)),
        (Held::Saturating, BinaryOp::Div) => {
            Some((IntMethod::SaturatingDiv, LibrarySite::SaturatingDiv))
        }
        (Held::Saturating, BinaryOp::Rem) => Some((
            IntMethod::of_operator(BinaryOp::Rem, Overflow::Checked)?,
            LibrarySite::SaturatingRem,
        )),
        (Held::Plain, _)
        | (
            Held::Wrapping | Held::Saturating,
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge,
        ) => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of an operator on two borrowed sets: the corresponding lazy operation, cloned
    /// and collected into the owned set Rust returns.
    fn set_operator_record(
        &self,
        bound: &Proof,
        op: BinaryOp,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let collection = bound.trait_ref.self_ty.peel_references();
        let Type::Std(kind @ (StdType::HashSet | StdType::BTreeSet), parts) = collection else {
            return None;
        };
        let element = parts.first()?;
        let cloning = bound.nested.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
                && proof.trait_ref.self_ty == *element
        })?;
        let cloning = self.trait_record(cloning, span)?;
        let (operation, method) = match op {
            BinaryOp::BitAnd => (CollectionMethod::Intersection, TraitMethod::BitAnd),
            BinaryOp::BitOr => (CollectionMethod::Union, TraitMethod::BitOr),
            BinaryOp::BitXor => (CollectionMethod::SymmetricDifference, TraitMethod::BitXor),
            BinaryOp::Sub => (CollectionMethod::Difference, TraitMethod::Sub),
            BinaryOp::Add
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => return None,
        };
        let namespace = if *kind == StdType::HashSet {
            RuntimeValue::HashSet
        } else {
            RuntimeValue::BTreeSet
        };
        let left = RecordParameter::Left.as_str();
        let right = RecordParameter::Right.as_str();
        let lazy = self.js.call(
            self.runtime_member(namespace, operation.as_str()),
            [self.js.ident(left), self.js.ident(right)],
        );
        let cloned = self.js.call(
            self.runtime_member(RuntimeValue::Iter, IterMethod::Cloned.as_str()),
            [lazy, cloning],
        );
        let iterator = Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty: Type::Std(StdType::Iterator, Tys::new(vec![element.clone()])),
            span,
        };
        let gathered = self.std_call_with(
            StdCall {
                item: from_iterator_item(collection, element)?,
                impls: &bound.nested,
                layouts: bound.layouts,
                caller: None,
                site: None,
            },
            &[&iterator],
            collection,
            span,
            vec![cloned],
        );
        let parameter = |name: &str| JsParam {
            name: name.to_string(),
            ty: Some(self.compile_type(collection)),
            optional: false,
        };
        Some(
            self.js.object([(
                method.as_str().to_string(),
                self.js
                    .arrow_expr(vec![parameter(left), parameter(right)], gathered),
            )]),
        )
    }

    /// The record of an operator trait or of `Index` for a number, a bool, text, a time value or an
    /// IP address: a member of the type's namespace. A `NonZero`'s operators are those of the
    /// integer it holds, and a `Wrapping`'s and a `Saturating`'s its wrapping and saturating
    /// functions. The runtime has none for a compound assignment, which is the operator applied to
    /// what the target holds.
    pub(super) fn operator_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if let TraitId::Std(StdTrait::Binary(op)) = bound.trait_ref.trait_id
            && matches!(
                bound.trait_ref.self_ty.peel_references(),
                Type::Std(StdType::HashSet | StdType::BTreeSet, _)
            )
        {
            return self.set_operator_record(bound, op, span);
        }
        // `u32 * Duration` multiplies the duration, the scalar first.
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Binary(BinaryOp::Mul))
            && matches!(
                bound.trait_ref.self_ty.peel_references(),
                Type::Int(IntType::U32)
            )
            && matches!(
                bound.trait_ref.types().next().map(Type::peel_references),
                Some(Type::Std(StdType::Duration, _))
            )
        {
            return Some(self.runtime_member(RuntimeValue::Duration, "ScalarMul"));
        }
        let (operand, held) = match bound.trait_ref.self_ty.peel_references() {
            Type::Std(StdType::NonZero, parts) => (parts.first()?, Held::Plain),
            Type::Std(StdType::Wrapping, parts) => (parts.first()?, Held::Wrapping),
            Type::Std(StdType::Saturating, parts) => (parts.first()?, Held::Saturating),
            other => (other, Held::Plain),
        };
        let namespace = match operand {
            Type::Int(int) => RuntimeValue::of_int(*int, self.program.integers),
            // An `f32` computed as an `f64` has the operators of one, which round nothing.
            Type::Float(FloatType::F32) if self.decided().single == Single::Double => {
                RuntimeValue::of_float(FloatType::F64)
            }
            Type::Float(float) => RuntimeValue::of_float(*float),
            Type::Bool => RuntimeValue::Bool,
            Type::Std(StdType::String, _) => self.string_namespace(),
            // `Cow<str> + &str` and `+ Cow<str>` append to the left side.
            Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str) => {
                self.string_namespace()
            }
            Type::Str => RuntimeValue::Str,
            Type::Std(StdType::Duration, _) => RuntimeValue::Duration,
            Type::Std(StdType::Instant, _) => RuntimeValue::Instant,
            Type::Std(StdType::SystemTime, _) => RuntimeValue::SystemTime,
            // An address's `Not`, `BitAnd` and `BitOr`, of its bits.
            Type::Std(StdType::Ipv4Addr, _) => RuntimeValue::Ipv4Addr,
            Type::Std(StdType::Ipv6Addr, _) => RuntimeValue::Ipv6Addr,
            Type::Unit
            | Type::Never
            | Type::Char
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => return None,
        };
        let js = &self.js;
        let trait_id = bound.trait_ref.trait_id;
        // In a crate without overflow checks, an integer's operator wraps; a wrapper's is its
        // own whatever the crate checks.
        let wrapping = matches!(operand, Type::Int(_))
            && held == Held::Plain
            && !self.decided().overflow.checks();
        let function_of = |op: BinaryOp| {
            wrapper_function(held, op).or_else(|| wrapping.then(|| wrapping_function(op)).flatten())
        };
        let self_ty = bound.trait_ref.self_ty.peel_references();
        let operand_ty = bound.trait_ref.types().next().unwrap_or(self_ty);
        if let TraitId::Std(StdTrait::Binary(op)) = trait_id
            && let (Some((function, site)), Some(method)) =
                (wrapper_site(held, op), TraitMethod::of_binary(op))
        {
            let left = RecordParameter::Left.as_str();
            let right = RecordParameter::Right.as_str();
            let called = js.call(
                self.runtime_member(namespace, function.as_str()),
                [
                    js.ident(left),
                    js.ident(right),
                    self.std_location(StdPanicSite::Library(site)),
                ],
            );
            let parameter = |name: &str, ty: &Type| JsParam {
                name: name.to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            };
            return Some(js.object([(
                method.as_str().to_string(),
                js.arrow_expr(
                    vec![parameter(left, self_ty), parameter(right, operand_ty)],
                    called,
                ),
            )]));
        }
        if let TraitId::Std(StdTrait::Binary(op)) = trait_id
            && let (Some(function), Some(method)) = (function_of(op), TraitMethod::of_binary(op))
        {
            return Some(js.object([(
                method.as_str().to_string(),
                self.runtime_member(namespace, function.as_str()),
            )]));
        }
        // A `NonZero`'s negation is its integer's, which overflows at the library's site of
        // `NonZero`'s impl, as through a bound Rust calls that impl.
        if trait_id == TraitId::Std(StdTrait::Unary(UnaryOp::Neg))
            && !wrapping
            && let Type::Std(StdType::NonZero, _) = bound.trait_ref.self_ty.peel_references()
            && let Type::Int(int) = operand
            && let Some(site) = non_zero_negation(*int)
        {
            let value = RecordParameter::Value.as_str();
            let negated = js.call(
                js.member(
                    self.runtime_member(
                        namespace,
                        TraitRecordMember::of_unary(UnaryOp::Neg).as_str(),
                    ),
                    TraitMethod::Neg.as_str(),
                ),
                [
                    js.ident(value),
                    self.std_location(StdPanicSite::Library(site)),
                ],
            );
            return Some(js.object([(
                TraitMethod::Neg.as_str().to_string(),
                js.arrow_expr(
                    vec![JsParam {
                        name: value.to_string(),
                        ty: Some(self.compile_type(operand)),
                        optional: false,
                    }],
                    negated,
                ),
            )]));
        }
        let negation = match held {
            Held::Wrapping => Some(IntMethod::WrappingNeg),
            Held::Saturating => Some(IntMethod::SaturatingNeg),
            Held::Plain => wrapping.then_some(IntMethod::WrappingNeg),
        };
        if trait_id == TraitId::Std(StdTrait::Unary(UnaryOp::Neg))
            && let Some(function) = negation
        {
            return Some(js.object([(
                TraitMethod::Neg.as_str().to_string(),
                self.runtime_member(namespace, function.as_str()),
            )]));
        }
        // A `Cow`'s, whose record says what it appends.
        let appended = matches!(operand, Type::Std(StdType::Cow, _))
            .then(|| cow_add_member(bound.trait_ref.types().next().map(Type::peel_references)));
        let record_of = |op: BinaryOp| appended.or_else(|| TraitRecordMember::of_binary(op));
        if let TraitId::Std(StdTrait::Binary(op)) = trait_id {
            let member = record_of(op)?;
            return Some(self.runtime_member(namespace, member.as_str()));
        }
        if let TraitId::Std(StdTrait::Unary(op)) = trait_id {
            let member = TraitRecordMember::of_unary(op);
            return Some(self.runtime_member(namespace, member.as_str()));
        }
        if trait_id == TraitId::Std(StdTrait::Index) {
            return Some(self.runtime_member(namespace, TraitRecordMember::Index.as_str()));
        }
        let TraitId::Std(StdTrait::Assign(op)) = trait_id else {
            return None;
        };
        let (record, combine, assign) = (
            record_of(op)?,
            TraitMethod::of_binary(op)?,
            TraitMethod::of_assign(op)?,
        );
        let target = RecordParameter::Left.as_str();
        let operand = RecordParameter::Right.as_str();
        let site = wrapper_site(held, op);
        let combine_function = match (site, function_of(op)) {
            (Some((function, _)), _) | (None, Some(function)) => {
                self.runtime_member(namespace, function.as_str())
            }
            (None, None) => js.member(
                self.runtime_member(namespace, record.as_str()),
                combine.as_str(),
            ),
        };
        // A target lent as the object itself, as a `Cow<str>` is, is handed by generic code in a
        // reference object, as generic code lends whatever it holds, and by its own type's code
        // as itself: the record reads it and assigns through it either way. Any other is a
        // reference object, whose value is replaced.
        let in_place = !self.reference_is_boxed(self_ty);
        let current = if in_place {
            js.call(self.runtime(RuntimeValue::Deref), [js.ident(target)])
        } else {
            js.member(js.ident(target), ReferenceField::Value.as_str())
        };
        let combined = js.call(
            combine_function,
            [current, js.ident(operand)]
                .into_iter()
                .chain(site.map(|(_, site)| self.std_location(StdPanicSite::Library(site)))),
        );
        let store = if in_place {
            js.call(
                self.runtime(RuntimeValue::AssignThrough),
                [js.ident(target), combined],
            )
        } else {
            js.assign(
                js.target_member(js.ident(target), ReferenceField::Value.as_str()),
                combined,
            )
        };
        let target_type = if in_place {
            js.ty_union(vec![
                self.compile_type(self_ty),
                self.runtime_type_with_arguments(
                    RuntimeType::Ref,
                    vec![self.compile_type(self_ty)],
                ),
            ])
        } else {
            self.compile_type(&Type::Reference {
                mutable: true,
                pointee: Ty::new(self_ty.clone()),
            })
        };
        let function = js.arrow(
            vec![
                JsParam {
                    name: target.to_string(),
                    ty: Some(target_type),
                    optional: false,
                },
                JsParam {
                    name: operand.to_string(),
                    ty: Some(self.compile_type(operand_ty)),
                    optional: false,
                },
            ],
            Some(js.ty_undefined()),
            vec![js.expr_stmt(store)],
        );
        Some(js.object([(assign.as_str().to_string(), function)]))
    }
}

/// The library's site where a signed `NonZero`'s negation overflows; an unsigned one has none.
const fn non_zero_negation(int: IntType) -> Option<LibrarySite> {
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

/// The record of `Add` of `Cow<str>` and `right`: another `Cow<str>`, or text.
pub(crate) fn cow_add_member(right: Option<&Type>) -> TraitRecordMember {
    if matches!(right, Some(Type::Std(StdType::Cow, _))) {
        TraitRecordMember::CowAddCow
    } else {
        TraitRecordMember::CowAdd
    }
}
