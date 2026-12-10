//! The witnesses of the standard library's impls of the operator traits, and the protocols they
//! conform to: the runtime's, of a number, a `bool`, a string, a span or a point of time, each a
//! caseless enum of the operator's method named for its trait in the namespace of its type.

use rydshift_ir::call::TraitId;
use rydshift_ir::operator::{BinaryOp, Overflow, UnaryOp};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

/// A trait of the standard library's that overloads an operator.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Operation {
    /// `Add`, `BitAnd`: a value of two.
    Binary(BinaryOp),
    /// `AddAssign`: the binary operator's value written to the place on its left.
    Assign(BinaryOp),
    /// `Neg` or `Not`.
    Unary(UnaryOp),
}

impl Operation {
    fn of(trait_id: TraitId) -> Option<Operation> {
        if let TraitId::Std(StdTrait::Binary(op)) = trait_id {
            return Some(Operation::Binary(op));
        }
        if let TraitId::Std(StdTrait::Assign(op)) = trait_id {
            return Some(Operation::Assign(op));
        }
        if let TraitId::Std(StdTrait::Unary(op)) = trait_id {
            return Some(Operation::Unary(op));
        }
        None
    }

    /// The trait's name, which names its witness in the namespace of a type and, followed by
    /// `Witness`, its protocol. A comparison has no trait of its own here.
    fn name(self) -> Option<String> {
        match self {
            Operation::Binary(op) => binary_name(op).map(str::to_owned),
            Operation::Assign(op) => binary_name(op).map(|name| format!("{name}Assign")),
            Operation::Unary(UnaryOp::Neg) => Some("Neg".to_owned()),
            Operation::Unary(UnaryOp::Not) => Some("Not".to_owned()),
        }
    }

    /// The binary operator the trait computes, itself or to assign it.
    fn binary(self) -> Option<BinaryOp> {
        match self {
            Operation::Binary(op) | Operation::Assign(op) => Some(op),
            Operation::Unary(UnaryOp::Neg | UnaryOp::Not) => None,
        }
    }

    /// Whether an integer's impl computes otherwise in a build without overflow checks.
    fn overflows(self) -> bool {
        match self {
            Operation::Binary(op) | Operation::Assign(op) => matches!(
                op,
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Shl | BinaryOp::Shr
            ),
            Operation::Unary(UnaryOp::Neg) => true,
            Operation::Unary(UnaryOp::Not) => false,
        }
    }

    /// Whether the standard library has an impl of the trait for a float.
    fn of_floats(self) -> bool {
        match self {
            Operation::Binary(op) | Operation::Assign(op) => matches!(
                op,
                BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem
            ),
            Operation::Unary(UnaryOp::Neg) => true,
            Operation::Unary(UnaryOp::Not) => false,
        }
    }

    /// Whether the standard library has an impl of the trait for `bool`.
    fn of_bools(self) -> bool {
        match self {
            Operation::Binary(op) | Operation::Assign(op) => {
                matches!(op, BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor)
            }
            Operation::Unary(UnaryOp::Not) => true,
            Operation::Unary(UnaryOp::Neg) => false,
        }
    }

    /// Whether an address has an impl of the operation: `&`, `|` and `!`, octet by octet.
    fn of_addresses(self) -> bool {
        match self {
            Operation::Binary(op) | Operation::Assign(op) => {
                matches!(op, BinaryOp::BitAnd | BinaryOp::BitOr)
            }
            Operation::Unary(UnaryOp::Not) => true,
            Operation::Unary(UnaryOp::Neg) => false,
        }
    }
}

/// The name of the trait that overloads `op`.
/// The name of the operator trait `trait_id`, which names its witness in the namespace of a
/// type: `Add`, `Neg`.
pub(crate) fn operator_name(trait_id: TraitId) -> Option<String> {
    Operation::of(trait_id).and_then(Operation::name)
}

/// The name of the compound assignment of `op`, which names its witness in the namespace of a
/// type: `AddAssign`.
pub(crate) fn assign_name(op: BinaryOp) -> Option<String> {
    Operation::Assign(op).name()
}

fn binary_name(op: BinaryOp) -> Option<&'static str> {
    Some(match op {
        BinaryOp::Add => "Add",
        BinaryOp::Sub => "Sub",
        BinaryOp::Mul => "Mul",
        BinaryOp::Div => "Div",
        BinaryOp::Rem => "Rem",
        BinaryOp::BitAnd => "BitAnd",
        BinaryOp::BitOr => "BitOr",
        BinaryOp::BitXor => "BitXor",
        BinaryOp::Shl => "Shl",
        BinaryOp::Shr => "Shr",
        BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
            return None;
        }
    })
}

/// `ty` without the shared references around it, which Swift holds as what they refer to.
fn referred(ty: &Type) -> &Type {
    if let Type::Reference {
        mutable: false,
        pointee,
    } = ty
    {
        referred(pointee)
    } else {
        ty
    }
}

impl SwiftCodegen<'_> {
    /// The protocol the witnesses of the operator's trait `trait_id` conform to: `AddWitness`.
    pub(crate) fn operator_protocol(&self, trait_id: TraitId, span: SpanId) -> Option<SwiftType> {
        let Some(name) = Operation::of(trait_id).and_then(Operation::name) else {
            self.error(
                span,
                "rydshift: an operator's protocol asked of a trait that overloads no operator",
            );
            return None;
        };
        Some(SwiftType::Named {
            path: vec![MODULE.to_owned(), format!("{name}Witness")],
            arguments: Vec::new(),
        })
    }

    /// The witness of the impl of `op` the standard library has for `ty` with `other` on its
    /// right: `Integer<Swift.Int32>.Add`, `RustDuration.Add` of `Duration + Duration`.
    pub(crate) fn operator_witness(
        &self,
        op: BinaryOp,
        ty: &Type,
        other: Option<&Type>,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.operation_witness(Operation::Binary(op), ty, other, None, span)
    }

    /// An operator witness selected in an item whose overflow decision is carried by its proof.
    pub(crate) fn operator_witness_decided(
        &self,
        op: BinaryOp,
        ty: &Type,
        other: Option<&Type>,
        overflow: Option<Overflow>,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.operation_witness(Operation::Binary(op), ty, other, overflow, span)
    }

    /// The witness of the impl of `op`'s compound assignment the standard library has for `ty`
    /// with `other` on its right: `Integer<Swift.Int32>.AddAssign`.
    pub(crate) fn assign_witness_decided(
        &self,
        op: BinaryOp,
        ty: &Type,
        other: Option<&Type>,
        overflow: Option<Overflow>,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.operation_witness(Operation::Assign(op), ty, other, overflow, span)
    }

    pub(crate) fn unary_witness_decided(
        &self,
        op: UnaryOp,
        ty: &Type,
        overflow: Option<Overflow>,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.operation_witness(Operation::Unary(op), ty, None, overflow, span)
    }

    fn operation_witness(
        &self,
        operation: Operation,
        ty: &Type,
        other: Option<&Type>,
        overflow: Option<Overflow>,
        span: SpanId,
    ) -> Option<SwiftType> {
        // The driver parses only the arithmetic and bitwise traits into operator traits.
        let Some(name) = operation.name() else {
            self.error(span, "rydshift: a comparison came as an operator trait");
            return None;
        };
        let ty = referred(ty);
        let other = other.map(referred);
        let unsupported = || {
            self.unsupported(
                Some(span),
                &format!("the standard library's `{name}` of this type"),
            )
        };
        let duration = |operand: &Type| matches!(operand, Type::Std(StdType::Duration, _));
        let instant = |operand: &Type| matches!(operand, Type::Std(StdType::Instant, _));
        let among = |kinds: &[BinaryOp]| operation.binary().is_some_and(|op| kinds.contains(&op));
        let namespace = match ty {
            // `u32 * Duration` multiplies as `Duration * u32` does.
            Type::Int(IntType::U32)
                if operation == Operation::Binary(BinaryOp::Mul) && other.is_some_and(duration) =>
            {
                return Some(
                    runtime_type(Runtime::RustDuration, Vec::new()).member("MulScalar", Vec::new()),
                );
            }
            Type::Int(int) => {
                return self.integer_witness(operation, *int, other, &name, overflow, span);
            }
            Type::Std(StdType::NonZero, held) => {
                return self.non_zero_witness(operation, held, other, &name, overflow, span);
            }
            Type::Std(StdType::Wrapping, held) => {
                return self.wrapper_witness(Runtime::Wrapping, held, &name, span);
            }
            Type::Std(StdType::Saturating, held) => {
                return self.wrapper_witness(Runtime::Saturating, held, &name, span);
            }
            Type::Float(float) if operation.of_floats() => {
                runtime_type(Runtime::Floating, vec![types::float(*float)])
            }
            Type::Bool if operation.of_bools() => runtime_type(Runtime::Boolean, Vec::new()),
            Type::Std(StdType::Ipv4Addr, _) if operation.of_addresses() => {
                runtime_type(Runtime::Ipv4Addr, Vec::new())
            }
            Type::Std(StdType::Ipv6Addr, _) if operation.of_addresses() => {
                runtime_type(Runtime::Ipv6Addr, Vec::new())
            }
            Type::Std(StdType::Duration, _)
                if among(&[BinaryOp::Add, BinaryOp::Sub, BinaryOp::Mul, BinaryOp::Div]) =>
            {
                runtime_type(Runtime::RustDuration, Vec::new())
            }
            // `Instant - Instant` is the duration between them.
            Type::Std(StdType::Instant, _)
                if operation == Operation::Binary(BinaryOp::Sub) && other.is_some_and(instant) =>
            {
                return Some(
                    runtime_type(Runtime::Instant, Vec::new()).member("SubInstant", Vec::new()),
                );
            }
            Type::Std(StdType::Instant, _) if among(&[BinaryOp::Add, BinaryOp::Sub]) => {
                runtime_type(Runtime::Instant, Vec::new())
            }
            Type::Std(StdType::SystemTime, _) if among(&[BinaryOp::Add, BinaryOp::Sub]) => {
                runtime_type(Runtime::SystemTime, Vec::new())
            }
            // `String + &str`, which pushes the text onto the string.
            Type::Std(StdType::String, _) if among(&[BinaryOp::Add]) => {
                runtime_type(Runtime::RustString, Vec::new())
            }
            // `Cow<str> + &str` and `Cow<str> + Cow<str>`, which append to the left side.
            Type::Std(StdType::Cow, parts)
                if among(&[BinaryOp::Add]) && parts.first() == Some(&Type::Str) =>
            {
                let right = if matches!(other, Some(Type::Std(StdType::Cow, _))) {
                    "Cow"
                } else {
                    "Str"
                };
                return Some(
                    self.swift_type(ty, Some(span))?
                        .member(&format!("{name}{right}"), Vec::new()),
                );
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::Array { .. }
            | Type::Tuple(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => return unsupported(),
        };
        Some(namespace.member(&name, Vec::new()))
    }

    /// The witness of an integer's impl of `operation`, named `name`: one that wraps where the
    /// build has no overflow checks and the two differ, and a shift's at the integer it shifts by.
    fn integer_witness(
        &self,
        operation: Operation,
        int: IntType,
        other: Option<&Type>,
        name: &str,
        overflow: Option<Overflow>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let named = if operation.overflows() && !self.witness_checks(overflow, span)? {
            format!("Wrapping{name}")
        } else {
            name.to_owned()
        };
        let arguments = if matches!(operation.binary(), Some(BinaryOp::Shl | BinaryOp::Shr)) {
            // The standard library shifts an integer by integers alone.
            let Some(Type::Int(amount)) = other else {
                self.error(
                    span,
                    "rydshift: an integer's shift by what is not an integer",
                );
                return None;
            };
            vec![types::integer(*amount)]
        } else {
            Vec::new()
        };
        Some(runtime_type(Runtime::Integer, vec![types::integer(int)]).member(&named, arguments))
    }

    /// The witness of a `NonZero`'s impl of `operation`, named `name`, which a `NonZero` holding
    /// `held` meets as the integer it holds: `|` and `|=` are the integer's, never zero of what
    /// is not, and `-` the runtime's, which checks at the line of `NonZero`'s impl for the width,
    /// as that impl tracks no caller, or the integer's wrapping negation where nothing checks.
    fn non_zero_witness(
        &self,
        operation: Operation,
        held: &[Type],
        other: Option<&Type>,
        name: &str,
        overflow: Option<Overflow>,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(Type::Int(int)) = held.first() else {
            self.error(span, "rydshift: a `NonZero` without the integer it holds");
            return None;
        };
        if operation.binary() == Some(BinaryOp::BitOr) {
            return self.integer_witness(operation, *int, other, name, overflow, span);
        }
        if operation == Operation::Unary(UnaryOp::Neg) && int.is_signed() {
            if !self.witness_checks(overflow, span)? {
                return self.integer_witness(operation, *int, other, name, overflow, span);
            }
            return Some(
                runtime_type(Runtime::Integer, vec![types::integer(*int)])
                    .member("NonZeroNeg", Vec::new()),
            );
        }
        // `|`, `|=` and a signed `-` are every operator `NonZero` has on its left.
        self.error(
            span,
            "rydshift: a `NonZero` operator the standard library does not have",
        );
        None
    }

    /// The witness named `name` of `wrapper`, the runtime's operators of a `Wrapping` or a
    /// `Saturating` of the integer `held` holds: whichever of it or of the integer is on the right,
    /// Swift holds both as the integer, and a shift of a `Wrapping` is by a `usize` alone.
    fn wrapper_witness(
        &self,
        wrapper: Runtime,
        held: &[Type],
        name: &str,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Some(Type::Int(int)) = held.first() else {
            self.error(
                span,
                "rydshift: a wrapper of an integer without the integer it holds",
            );
            return None;
        };
        Some(runtime_type(wrapper, vec![types::integer(*int)]).member(name, Vec::new()))
    }

    /// Whether an integer's operator handed on as a witness checks for overflow: as the crate
    /// does, where every item of the module does alike, since a witness is chosen without the
    /// item it is in.
    pub(super) fn witness_checks(&self, selected: Option<Overflow>, span: SpanId) -> Option<bool> {
        if let Some(overflow) = selected {
            return Some(overflow.checks());
        }
        let krate = self.context.krate;
        let checks = krate.decisions.crate_wide().overflow.checks();
        let differs = krate.decisions.items().any(|(symbol, decided)| {
            decided.overflow.checks() != checks
                && krate
                    .symbols
                    .get(symbol)
                    .is_none_or(|item| item.module == self.module.id)
        });
        // The driver records the choice of the item that selects each proof; only a proof made
        // without one reaches here.
        if differs {
            self.error(
                span,
                "rydshift: an integer's operator handed on as a witness without the overflow behavior of the item that chose it",
            );
            return None;
        }
        Some(checks)
    }
}
