//! `?`: what an `Ok`, a `Some` or a poll of a result holds, after a `return` of the failure as
//! what the function gives.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::{Expression, TryType};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::items::objects::errors::boxes_error;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// Whether `proof` is of `From<T> for T`, which gives its value back.
fn identity(proof: &Proof) -> bool {
    matches!(proof.source, ProofSource::Standard)
        && proof.trait_ref.arguments.first() == Some(&proof.trait_ref.self_ty)
}

/// How `?` converts the error it returns.
enum Converted<'proof> {
    /// It returns the error as it is.
    Kept,
    /// By the `From::from` of the crate's impl, of this witness.
    Witness(SwiftType),
    /// Into a `Box<dyn Error>`, from the error type `source`, by the standard library's `From`,
    /// whose proof is `proof`.
    BoxedError {
        source: &'proof Type,
        proof: &'proof Proof,
    },
    /// `ErrorKind` into `io::Error`.
    IoErrorKind,
}

/// Which of the types whose `Try` the translation makes `ty`, what `?` is applied to, is.
fn tried_shape(ty: &Type) -> Option<TryType> {
    let Type::Std(std_type, arguments) = ty else {
        return None;
    };
    let result = |held: Option<&Type>| matches!(held, Some(Type::Std(StdType::Result, _)));
    if *std_type == StdType::Option {
        return Some(TryType::Option);
    }
    if *std_type == StdType::Result {
        return Some(TryType::Result);
    }
    if *std_type == StdType::ControlFlow {
        return Some(TryType::ControlFlow);
    }
    if *std_type != StdType::Poll {
        return None;
    }
    if result(arguments.first()) {
        return Some(TryType::PollResult);
    }
    if let Some(Type::Std(StdType::Option, held)) = arguments.first()
        && result(held.first())
    {
        return Some(TryType::PollOptionResult);
    }
    None
}

impl<'ir> Lowering<'ir, '_> {
    /// `operand?`: what an `Ok` or a `Some` holds, or the poll of what a ready `Ok` holds, after
    /// a `return` of the failure as `returns`, what the function gives, holds it.
    pub(crate) fn try_value(
        &mut self,
        operand: &'ir Expression,
        returns: TryType,
        conversion: Option<&Proof>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // The error is converted by `From::from` of the impl the proof selects: the crate's, or
        // the standard library's that boxes an error or text as a `dyn Error`.
        let converted = match conversion {
            Some(proof) if identity(proof) => Converted::Kept,
            Some(proof)
                if matches!(proof.source, ProofSource::Standard)
                    && boxes_error(&proof.trait_ref.self_ty)
                    && let Some(source) = proof.trait_ref.arguments.first() =>
            {
                Converted::BoxedError { source, proof }
            }
            Some(proof)
                if matches!(proof.source, ProofSource::Standard)
                    && matches!(proof.trait_ref.self_ty, Type::Std(StdType::IoError, _))
                    && matches!(
                        proof.trait_ref.arguments.first(),
                        Some(Type::Std(StdType::IoErrorKind, _))
                    ) =>
            {
                Converted::IoErrorKind
            }
            Some(proof) => Converted::Witness(self.module.witness_type(proof, span)?),
            None => Converted::Kept,
        };
        // In a short-circuiting fold an impl writes its own of, what the driver hands as a flow is
        // the fold's result, or what its default makes of it.
        let shape =
            tried_shape(&operand.ty).or((returns == TryType::Flow).then_some(TryType::Flow));
        let Some(shape) = shape else {
            self.module
                .error(span, "rydshift: `?` on a type the resolver never hands on");
            return None;
        };
        let value = self.value(operand, out)?;
        let tried = self.spill_typed(value, &operand.ty, span, out)?;
        // What the failure is read as where `?` returns it, and what `?` gives otherwise.
        let (failure, given) = match shape {
            // What stops the flow stops the fold, which returns it as its own flow's stop.
            TryType::Flow => {
                let stop = self.fresh("stop");
                let mut then = Vec::new();
                self.returning_settled(
                    SwiftExpression::Implicit("stop".to_owned())
                        .call(vec![SwiftExpression::name(&stop)]),
                    &mut then,
                )?;
                out.push(Statement::IfCase {
                    case: "stop".to_owned(),
                    bindings: vec![Some(stop)],
                    value: tried.clone(),
                    then,
                });
                return Some(SwiftExpression::Forced(Box::new(tried.member("proceeded"))));
            }
            TryType::Option if returns == TryType::Flow => {
                self.module.error(
                    span,
                    "rydshift: `?` of an `Option` in a short-circuiting fold",
                );
                return None;
            }
            TryType::Option => {
                let mut then = Vec::new();
                self.returning_settled(SwiftExpression::Literal(Literal::Nil), &mut then)?;
                out.push(Statement::If {
                    condition: SwiftExpression::Binary {
                        operator: "==",
                        lhs: Box::new(tried.clone()),
                        rhs: Box::new(SwiftExpression::Literal(Literal::Nil)),
                    },
                    then,
                    otherwise: None,
                });
                return Some(SwiftExpression::Forced(Box::new(tried)));
            }
            TryType::Result | TryType::ControlFlow => {
                (Failure::Err(tried.clone()), tried.member("okValue"))
            }
            TryType::PollResult => (
                Failure::Optional(tried.clone().member("readyError").call(Vec::new())),
                tried.member("readyOk").call(Vec::new()),
            ),
            TryType::PollOptionResult => (
                Failure::Optional(tried.clone().member("readySomeError").call(Vec::new())),
                tried.member("readySomeOk").call(Vec::new()),
            ),
        };
        let mut then = Vec::new();
        let bound = self.fresh("failure");
        let error = match &failure {
            Failure::Err(result) => result.clone().member("errValue"),
            Failure::Optional(_) => SwiftExpression::name(&bound),
        };
        let error = match converted {
            Converted::Kept => error,
            Converted::Witness(witness) => SwiftExpression::TypeName(witness)
                .member("from")
                .call(vec![error])
                .tried(),
            Converted::BoxedError { source, proof } => {
                self.boxed_error(error, source, std::slice::from_ref(proof), span, &mut then)?
            }
            Converted::IoErrorKind => Runtime::IoError
                .value()
                .member("fromKind")
                .call(vec![error]),
        };
        let residual = SwiftExpression::Implicit("err".to_owned()).call(vec![error]);
        let residual = match returns {
            TryType::Result | TryType::ControlFlow => residual,
            TryType::PollResult => {
                SwiftExpression::Implicit("ready".to_owned()).call(vec![residual])
            }
            TryType::PollOptionResult => SwiftExpression::Implicit("ready".to_owned()).call(vec![
                SwiftExpression::Implicit("some".to_owned()).call(vec![residual]),
            ]),
            TryType::Option => {
                self.module.error(
                    span,
                    "rydshift: `?` returns an error from what gives an `Option`",
                );
                return None;
            }
            TryType::Flow => {
                self.module
                    .error(span, "rydshift: `?` of an error in a short-circuiting fold");
                return None;
            }
        };
        self.returning_settled(residual, &mut then)?;
        out.push(match failure {
            Failure::Err(result) => Statement::If {
                condition: SwiftExpression::Prefix {
                    operator: "!",
                    operand: Box::new(result.member("isOk")),
                },
                then,
                otherwise: None,
            },
            Failure::Optional(error) => Statement::IfCase {
                case: "some".to_owned(),
                bindings: vec![Some(bound)],
                value: error,
                then,
            },
        });
        Some(given)
    }
}

/// Where `?` finds the failure it returns: the error of a result that is no `Ok`, or what an
/// optional error of a poll holds.
enum Failure {
    Err(SwiftExpression),
    Optional(SwiftExpression),
}
