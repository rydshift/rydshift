//! The methods of the operator traits and of `PartialEq`, called by name, and the discriminant an
//! enum's derived comparisons read.

use rydshift_ir::call::{Call, Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;
use crate::items::DISCRIMINANT;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// The proof of the impl a call of an operator's method selects.
    fn operator_proof(&self, call: &'ir Call, span: SpanId) -> Option<&'ir Proof> {
        let proof = call.proofs.first();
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
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let [lhs, rhs] = arguments else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
        self.binary(op, lhs, rhs, Some(proof), span, out)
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
                let proof = self.operator_proof(call, span)?;
                self.operator_by(op, proof, arguments, span, out)
            }
            OpsFunction::Assign(_)
            | OpsFunction::Unary(_)
            | OpsFunction::Index
            | OpsFunction::IndexMut
            | OpsFunction::DerefMut
            | OpsFunction::AsRef => self.module.unsupported(
                Some(span),
                &format!("the standard library's `{function:?}`"),
            ),
        }
    }

    pub(crate) fn cmp_call(
        &mut self,
        function: CmpFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        match function {
            CmpFunction::PartialEq | CmpFunction::PartialNe => {
                let proof = self.operator_proof(call, span)?;
                let op = if function == CmpFunction::PartialEq {
                    BinaryOp::Eq
                } else {
                    BinaryOp::Ne
                };
                // A proof of the standard library's is of a primitive, which `==` compares.
                let proof = match proof.source {
                    ProofSource::Standard => None,
                    ProofSource::Local(_)
                    | ProofSource::Builtin
                    | ProofSource::EnclosingBound { .. }
                    | ProofSource::AssociatedTypeBound { .. }
                    | ProofSource::Vtable { .. }
                    | ProofSource::TypeName(_)
                    | ProofSource::HandedTypeName(_) => Some(proof),
                };
                let [lhs, rhs] = arguments else {
                    self.module
                        .error(span, "rydshift: a comparison of other than two values");
                    return None;
                };
                self.binary(op, lhs, rhs, proof, span, out)
            }
            CmpFunction::DiscriminantValue => {
                let value = self.one(arguments, span, out)?;
                Some(value.member(DISCRIMINANT))
            }
            CmpFunction::Max
            | CmpFunction::Min
            | CmpFunction::MinMethod
            | CmpFunction::MaxMethod
            | CmpFunction::Clamp
            | CmpFunction::PartialLt
            | CmpFunction::PartialLe
            | CmpFunction::PartialGt
            | CmpFunction::PartialGe
            | CmpFunction::PartialCmp
            | CmpFunction::OrdCmp
            | CmpFunction::OrderingThen
            | CmpFunction::OrderingThenWith
            | CmpFunction::OrderingReverse
            | CmpFunction::OrderingIsLt
            | CmpFunction::OrderingIsLe
            | CmpFunction::OrderingIsGt
            | CmpFunction::OrderingIsGe
            | CmpFunction::OrderingIsEq
            | CmpFunction::OrderingIsNe => self.module.unsupported(
                Some(span),
                &format!("the standard library's `{function:?}`"),
            ),
        }
    }
}
