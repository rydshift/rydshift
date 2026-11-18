//! The proofs of a call of `Try::from_output`, `Try::branch` or `FromResidual::from_residual`.

use rustc_middle::ty::{GenericArgsRef, TypeVisitableExt};
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::types::Type;
use rydshift_ir::types::tried::{Family, family};

use super::super::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// In a short-circuiting fold an impl writes its own of they are of the runtime's flow;
    /// elsewhere of the impl of `Try`, or of `FromResidual` of the residual, they select.
    pub(super) fn tried_impls(
        &self,
        function: OptionResultFunction,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) -> Vec<Proof> {
        let mut types = generic_args.types();
        let Some(tried) = types.next() else {
            return Vec::new();
        };
        if self.resolver.resolving_short_circuiting_fold() {
            return Vec::new();
        }
        let residual: Vec<_> = types.collect();
        let (trait_id, arguments) = if function == OptionResultFunction::TryFromResidual {
            (StdTrait::FromResidual, &residual[..])
        } else {
            (StdTrait::Try, &[][..])
        };
        // A type the item's own bounds hide the standard library's impls for, which the
        // standard library's family it is of says, is proved by those impls.
        let resolved = self.ty(tried, span);
        let resolved_arguments: Vec<Type> = arguments
            .iter()
            .map(|argument| self.ty(*argument, span))
            .collect();
        // A result made of another's error converts it, by a `From` rustc proves.
        let converted = if let Some(Family::Result(_, error)) = family(&resolved)
            && let Some(Some(Family::Result(_, source))) = resolved_arguments.first().map(family)
        {
            error != source
        } else {
            false
        };
        if family(&resolved).is_some() && !converted && tried.has_aliases() {
            return vec![Proof::standard(
                TraitRef {
                    trait_id: TraitId::Std(trait_id),
                    self_ty: resolved,
                    arguments: resolved_arguments,
                },
                Vec::new(),
            )];
        }
        vec![self.prove(trait_id, tried, arguments, span)]
    }
}
