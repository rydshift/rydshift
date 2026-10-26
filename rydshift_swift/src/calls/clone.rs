//! `Clone::clone` and `Default::default`, by the impl their proof selects.

use rydshift_ir::call::{Call, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::clone::CloneFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// Whether a clone of a value of `ty` is the value: Swift copies it, and nothing it holds is
/// shared with the copy.
fn copied(ty: &Type) -> bool {
    match ty {
        Type::Unit | Type::Bool | Type::Char | Type::Str | Type::Int(_) | Type::Float(_) => true,
        Type::Reference { mutable, .. } => !mutable,
        Type::Tuple(parts) => parts.iter().all(copied),
        Type::Never
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => false,
    }
}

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
        match &proof.source {
            ProofSource::Local(implementation) => {
                let witness = self.local_witness(*implementation, span)?;
                let values = self.operands(arguments.iter(), out)?;
                Some(witness.member(method).call(values).tried())
            }
            ProofSource::Standard
                if function == CloneFunction::Clone && copied(&proof.trait_ref.self_ty) =>
            {
                self.one(arguments, span, out)
            }
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => self
                .module
                .unsupported(Some(span), "this impl of `Clone` or `Default`"),
        }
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
