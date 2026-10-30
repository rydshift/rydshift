//! `Clone::clone` and `Default::default`, by the impl their proof selects.

use rydshift_ir::call::{Call, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn clone_call(
        &mut self,
        function: CloneFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = call.proofs.first() else {
            self.module.error(
                span,
                "rydshift: a call of `Clone` or `Default` without its impl",
            );
            return None;
        };
        let method = match function {
            CloneFunction::Clone => "clone",
            CloneFunction::Default => "default",
            CloneFunction::CloneFrom => {
                return self.module.unsupported(Some(span), "`clone_from`");
            }
        };
        if function == CloneFunction::Default {
            let witness = self.witness(proof, span)?;
            return Some(witness.member(method).call(Vec::new()).tried());
        }
        // A vector of elements with glue drops the clones made before one that panics, with glue
        // no witness can be handed.
        if let (ProofSource::Standard, Type::Std(StdType::Vec, elements)) =
            (&proof.source, &proof.trait_ref.self_ty)
            && let Some(element) = elements.first()
            && let Some(dropping) = self.glue_drop(element, span)?
        {
            let Some(element_proof) = proof.nested.first() else {
                self.module.error(
                    span,
                    "rydshift: a call of `Clone` or `Default` without its impl",
                );
                return None;
            };
            let cloning = self.module.witness_type(element_proof, span)?;
            let vector = self.ty(&proof.trait_ref.self_ty, span)?;
            let Some(value) = self.operands(arguments.iter(), out)?.into_iter().next() else {
                self.module
                    .error(span, "rydshift: a method of a vector without the vector");
                return None;
            };
            return Some(
                SwiftExpression::TypeName(vector)
                    .member("cloned")
                    .call(vec![
                        value.member("elements"),
                        SwiftExpression::Metatype(cloning),
                        dropping,
                    ])
                    .tried(),
            );
        }
        let witness = self.witness(proof, span)?;
        let values = self.operands(arguments.iter(), out)?;
        Some(witness.member(method).call(values).tried())
    }
}
