//! `Clone::clone` and `Default::default`, by the impl their proof selects.

use rydshift_ir::call::{Call, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::symbol::SpanId;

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
            let ProofSource::Local(implementation) = &proof.source else {
                return self
                    .module
                    .unsupported(Some(span), "the standard library's `Default`");
            };
            let witness = self.local_witness(*implementation, span)?;
            return Some(witness.member(method).call(Vec::new()).tried());
        }
        let witness = self.witness(proof, span)?;
        let values = self.operands(arguments.iter(), out)?;
        Some(witness.member(method).call(values).tried())
    }

    /// The namespace of the trait impl `implementation` of the crate's, as a value.
    pub(crate) fn local_witness(
        &self,
        implementation: rydshift_ir::symbol::SymbolId,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(path) = self
            .module
            .context
            .index
            .witness(self.module.context.krate, implementation)
        else {
            self.module
                .error(span, "rydshift: a trait impl the crate does not have");
            return None;
        };
        let (root, members) = path.split_first()?;
        Some(
            members
                .iter()
                .fold(SwiftExpression::name(root), |path, member| {
                    path.member(member)
                }),
        )
    }
}
