//! The methods of the operator traits and of `PartialEq`, called by name, and the discriminant an
//! enum's derived comparisons read.

use rydshift_ir::call::std_methods::{StdTraitMethod, StdTraitMethodName};
use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::iterators::owning::Called;
use crate::body::Lowering;
use crate::body::operators::{BinaryOperation, assign_method, by_witness, operator_method};
use crate::items::DISCRIMINANT;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::{lends_object, timed};
use rydshift_ir::located::handed_location;

impl<'ir> Lowering<'ir, '_> {
    /// The proof of the impl of `trait_id` a call of one of its methods selects: the call has
    /// one of each bound the method declares, its trait's supertraits too.
    fn operator_proof(
        &self,
        call: &'ir Call,
        trait_id: StdTrait,
        span: SpanId,
    ) -> Option<&'ir Proof> {
        let proof = call
            .proofs
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(trait_id));
        if proof.is_none() {
            self.module.error(
                span,
                "rydshift: a call of an operator's method without its impl",
            );
        }
        proof
    }

    /// `op` of `arguments` by the impl `proof` selects.
    fn operator_by(
        &mut self,
        op: BinaryOp,
        proof: &'ir Proof,
        arguments: &'ir [Expression],
        caller: Option<rydshift_ir::symbol::CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let [lhs, rhs] = arguments else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
        let operation = BinaryOperation {
            op,
            lhs,
            rhs,
            proof: Some(proof),
            caller,
        };
        self.binary(operation, span, out)
    }

    pub(crate) fn ops_call(
        &mut self,
        function: OpsFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match function {
            OpsFunction::Binary(op) => {
                let proof = self.operator_proof(call, operator_trait(op), span)?;
                self.operator_by(op, proof, arguments, handed_location(call), span, out)
            }
            // `AddAssign::add_assign(&mut place, value)` of a primitive is `place += value`.
            OpsFunction::Assign(op) => {
                let [target, value] = arguments else {
                    self.module.error(
                        span,
                        "rydshift: a compound assignment of other than two operands",
                    );
                    return None;
                };
                // A trait object assigns through its own witness, by the impl its vtable holds,
                // handed the `MutRef` a `&mut` of it is, or one of the object a `&mut` of it is.
                if let Some(proof) = call.proofs.iter().find(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::Assign(op))
                        && matches!(proof.source, ProofSource::Vtable { .. })
                }) {
                    let witness = self.witness(proof, span)?;
                    let mut values = self.operands(arguments.iter(), out)?;
                    if lends_object(&target.ty)
                        && let Some(object) = values.first_mut()
                    {
                        *object = Runtime::MutRef
                            .value()
                            .member("of")
                            .call(vec![object.clone()]);
                    }
                    let called = witness.member(&assign_method(op)).call(values).tried();
                    let called = match handed_location(call) {
                        Some(caller) => self.hand_runtime_caller(called, caller, span)?,
                        None => called,
                    };
                    out.push(Statement::Expression(called));
                    return Some(SwiftExpression::Tuple(Vec::new()));
                }
                let ExpressionKind::Borrow {
                    mutable: true,
                    place,
                } = &target.kind
                else {
                    self.module.error(
                        span,
                        "rydshift: a compound assignment without its mutable receiver borrow",
                    );
                    return None;
                };
                if timed(&place.ty) {
                    self.assign_operated(op, place, value, handed_location(call), span, out)?;
                    return Some(SwiftExpression::Tuple(Vec::new()));
                }
                let proof = self.operator_proof(call, StdTrait::Assign(op), span)?;
                // `String += &str` pushes the text onto the string.
                let string = matches!(place.ty, Type::Std(StdType::String, _));
                if !string && by_witness(proof, [&place.ty, &value.ty].into_iter()) {
                    // The impl's method is handed the place borrowed, then the value.
                    let witness = self.witness(proof, span)?;
                    let values = self.operands(arguments.iter(), out)?;
                    let called = witness.member(&assign_method(op)).call(values).tried();
                    let called = match handed_location(call) {
                        Some(caller) => self.hand_runtime_caller(called, caller, span)?,
                        None => called,
                    };
                    out.push(Statement::Expression(called));
                    return Some(SwiftExpression::Tuple(Vec::new()));
                }
                if string {
                    self.caller_consumed |= handed_location(call).is_some();
                }
                self.compound_assign(op, place, value, handed_location(call), span, out)?;
                Some(SwiftExpression::Tuple(Vec::new()))
            }
            OpsFunction::Unary(op) => {
                let proof = self.operator_proof(call, StdTrait::Unary(op), span)?;
                let [operand] = arguments else {
                    self.module.error(
                        span,
                        "rydshift: a unary operator with other than one operand",
                    );
                    return None;
                };
                self.unary_by(op, operand, proof, handed_location(call), span, out)
            }
            OpsFunction::Index => self.std_trait_method(
                StdTraitMethod {
                    trait_id: StdTrait::Index,
                    method: StdTraitMethodName::Index,
                },
                call,
                arguments,
                span,
                out,
            ),
            OpsFunction::IndexMut => self.std_trait_method(
                StdTraitMethod {
                    trait_id: StdTrait::IndexMut,
                    method: StdTraitMethodName::IndexMut,
                },
                call,
                arguments,
                span,
                out,
            ),
            OpsFunction::DerefMut => self.std_trait_method(
                StdTraitMethod {
                    trait_id: StdTrait::DerefMut,
                    method: StdTraitMethodName::DerefMut,
                },
                call,
                arguments,
                span,
                out,
            ),
            OpsFunction::AsRef => {
                let Some(view) = call.proofs.first().and_then(|proof| {
                    if let TraitId::Std(StdTrait::View(view)) = proof.trait_ref.trait_id {
                        Some(view)
                    } else {
                        None
                    }
                }) else {
                    self.module.error(
                        span,
                        "rydshift: a view operation without the impl of its view trait",
                    );
                    return None;
                };
                self.std_trait_method(
                    StdTraitMethod {
                        trait_id: StdTrait::View(view),
                        method: StdTraitMethodName::View(view),
                    },
                    call,
                    arguments,
                    span,
                    out,
                )
            }
        }
    }

    /// `place op= value` of a span or a point of time, whose impl assigns what its operator
    /// gives: `*self = *self + rhs`. The place is borrowed before the value is evaluated.
    fn assign_operated(
        &mut self,
        op: BinaryOp,
        place: &'ir Expression,
        value: &'ir Expression,
        caller: Option<rydshift_ir::symbol::CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let target = self.place(place, out)?;
        let operand = self.value(value, out)?;
        let witness = self
            .module
            .operator_witness(op, &place.ty, Some(&value.ty), span)?;
        let operated = SwiftExpression::TypeName(witness)
            .member(operator_method(op))
            .call(vec![target.clone(), operand])
            .tried();
        let operated = match caller {
            Some(caller) => self.hand_runtime_caller(operated, caller, span)?,
            None => operated,
        };
        out.push(Statement::Assign {
            target,
            value: operated,
        });
        Some(())
    }

    pub(crate) fn cmp_call(
        &mut self,
        function: CmpFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match Comparison::of(function) {
            Comparison::Operator(op) => {
                let proof = self.operator_proof(call, operator_trait(op), span)?;
                self.operator_by(op, proof, arguments, handed_location(call), span, out)
            }
            Comparison::Witness(method, trait_id) => {
                let proof = self.operator_proof(call, trait_id, span)?;
                let witness = self.witness(proof, span)?;
                let values = self.operands(arguments.iter(), out)?;
                Some(witness.member(method).call(values).tried())
            }
            Comparison::Ordering(method, handed) => {
                let mut values = self.operands(arguments.iter(), out)?;
                // A closure that owns a value is dropped as `then_with` returns, called or not.
                let owned = match handed {
                    Handed::Values => Vec::new(),
                    Handed::Closure => self.owned_closures(
                        &mut values,
                        arguments,
                        None,
                        Called::ByValue,
                        span,
                        out,
                    )?,
                };
                let mut values = values.into_iter();
                let Some(ordering) = values.next() else {
                    self.module.error(
                        span,
                        "rydshift: a method of `Ordering` without its receiver",
                    );
                    return None;
                };
                let called = ordering.member(method).call(values.collect());
                match handed {
                    Handed::Values => Some(called),
                    Handed::Closure => self.dropping_owned_after_made(
                        called.tried(),
                        owned,
                        &Type::Std(StdType::Ordering, Tys::new(Vec::new())),
                        span,
                    ),
                }
            }
            Comparison::Discriminant => {
                let value = self.one(arguments, span, out)?;
                Some(value.member(DISCRIMINANT))
            }
        }
    }
}

/// How a function of `cmp` is translated.
enum Comparison {
    /// As the operator, by the impl its proof selects.
    Operator(BinaryOp),
    /// As this method of the witness of `trait_id` its proof selects.
    Witness(&'static str, StdTrait),
    /// As this method of the runtime's `Ordering`, on the first argument.
    Ordering(&'static str, Handed),
    /// As the discriminant an enum's derived comparisons read.
    Discriminant,
}

/// What a method of `Ordering` is handed after it: values, or a closure it may run, which may
/// panic.
#[derive(Clone, Copy)]
enum Handed {
    Values,
    Closure,
}

impl Comparison {
    fn of(function: CmpFunction) -> Comparison {
        match function {
            CmpFunction::PartialEq => Comparison::Operator(BinaryOp::Eq),
            CmpFunction::PartialNe => Comparison::Operator(BinaryOp::Ne),
            // The witness of `PartialEq` carries what the program's impl of `Eq` writes.
            CmpFunction::AssertReceiverIsTotalEq => {
                Comparison::Witness("assertReceiverIsTotalEq", StdTrait::PartialEq)
            }
            CmpFunction::PartialLt => Comparison::Operator(BinaryOp::Lt),
            CmpFunction::PartialLe => Comparison::Operator(BinaryOp::Le),
            CmpFunction::PartialGt => Comparison::Operator(BinaryOp::Gt),
            CmpFunction::PartialGe => Comparison::Operator(BinaryOp::Ge),
            CmpFunction::PartialCmp => Comparison::Witness("partialCmp", StdTrait::PartialOrd),
            CmpFunction::OrdCmp => Comparison::Witness("cmp", StdTrait::Ord),
            CmpFunction::Max | CmpFunction::MaxMethod => Comparison::Witness("max", StdTrait::Ord),
            CmpFunction::Min | CmpFunction::MinMethod => Comparison::Witness("min", StdTrait::Ord),
            CmpFunction::Clamp => Comparison::Witness("clamp", StdTrait::Ord),
            CmpFunction::OrderingThen => Comparison::Ordering("then", Handed::Values),
            CmpFunction::OrderingReverse => Comparison::Ordering("reverse", Handed::Values),
            CmpFunction::OrderingIsLt => Comparison::Ordering("isLt", Handed::Values),
            CmpFunction::OrderingIsLe => Comparison::Ordering("isLe", Handed::Values),
            CmpFunction::OrderingIsGt => Comparison::Ordering("isGt", Handed::Values),
            CmpFunction::OrderingIsGe => Comparison::Ordering("isGe", Handed::Values),
            CmpFunction::OrderingIsEq => Comparison::Ordering("isEq", Handed::Values),
            CmpFunction::OrderingIsNe => Comparison::Ordering("isNe", Handed::Values),
            CmpFunction::DiscriminantValue => Comparison::Discriminant,
            CmpFunction::OrderingThenWith => Comparison::Ordering("thenWith", Handed::Closure),
        }
    }
}

/// The trait whose method `op` is.
fn operator_trait(op: BinaryOp) -> StdTrait {
    match op {
        BinaryOp::Eq | BinaryOp::Ne => StdTrait::PartialEq,
        BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => StdTrait::PartialOrd,
        BinaryOp::Add
        | BinaryOp::Sub
        | BinaryOp::Mul
        | BinaryOp::Div
        | BinaryOp::Rem
        | BinaryOp::BitAnd
        | BinaryOp::BitOr
        | BinaryOp::BitXor
        | BinaryOp::Shl
        | BinaryOp::Shr => StdTrait::Binary(op),
    }
}
