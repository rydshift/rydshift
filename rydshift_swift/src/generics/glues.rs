//! What generic code is handed to drop its type parameters' values: the glue type of each
//! parameter whose values it may drop, and the refusal of what it would drop none of.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamId, GenericParamKind, Generics, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::callables::erased_by;
use super::crossed;
use crate::SwiftCodegen;
use crate::drops::Glue;
use crate::runtime::Runtime;
use crate::swift::{Expression, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The type parameters of `params` whose values generic code of them may drop, which it is
    /// handed a glue type for: not those it takes as function types, which drop
    /// what they hold themselves or are refused glue.
    pub(crate) fn dropped_params<'param, 'bound>(
        &self,
        params: impl Iterator<Item = &'param GenericParam>,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
    ) -> Vec<&'param GenericParam> {
        params
            .filter(|param| self.drops_values(param, bounds.clone()))
            .collect()
    }

    /// The type parameters of a type whose values its `_drop` may drop, which it is handed a
    /// glue type for. A type takes none as a function type.
    pub(crate) fn type_dropped_params<'param>(
        &self,
        generics: &'param Generics,
    ) -> Vec<&'param GenericParam> {
        generics
            .params
            .iter()
            .filter(|param| self.drops_values(param, generics.bounds.iter()))
            .collect()
    }

    /// Whether generic code is handed a glue type for values of `param`, held to `bounds`.
    fn drops_values<'bound>(
        &self,
        param: &GenericParam,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
    ) -> bool {
        Self::holds_droppable(param) && !erased_by(param, bounds)
    }

    /// Whether a value of `param`, held to `bounds`, may have glue that generic code runs.
    fn holds_droppable(param: &GenericParam) -> bool {
        matches!(param.kind, GenericParamKind::Type) && param.may_need_drop && !param.id.is_self
    }

    /// The glue types a call hands generic code, one for each of `params` whose values it may
    /// drop, at the type `arguments` has at its place. A parameter of `owning` is the runtime's
    /// `Owning`, which drops what it holds itself. `proofs` are of those of `proven` that take one.
    pub(crate) fn drop_glue_arguments<'param, 'bound>(
        &self,
        params: impl Iterator<Item = &'param GenericParam>,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
        owning: &[GenericParamId],
        arguments: &[Type],
        (proven, proofs): (impl Iterator<Item = &'bound TraitRef>, &[Proof]),
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        let types = params.filter(|param| matches!(param.kind, GenericParamKind::Type));
        let handed: Vec<(&TraitRef, &Proof)> = proven
            .filter(|bound| self.proof_bearing(bound))
            .zip(proofs)
            .collect();
        let mut glues = Vec::new();
        for (param, argument) in types.zip(arguments) {
            if !self.drops_values(param, bounds.clone()) {
                // A parameter of an impl taken as a function type is handed no glue type.
                if param.may_need_drop
                    && erased_by(param, bounds.clone())
                    && !owning.contains(&param.id)
                    && self.glue(argument) != Glue::Nothing
                {
                    self.error(
                        span,
                        "rydshift: a droppable callable parameter was not classified as owning",
                    );
                    return None;
                }
                continue;
            }
            let generic = Type::Parameter(param.id.clone());
            let glue = if let Some(asserted) =
                self.asserted_glue(param, bounds.clone(), argument, span)
            {
                asserted?
            } else if let Some(formed) = self.formed_cow_glue(&generic, argument, &handed, span) {
                formed?
            } else {
                self.drop_glue_type(argument, span)?
            };
            glues.push(Expression::Metatype(glue));
        }
        Some(glues)
    }

    /// The glue of `argument` handed to `param`, where `param` is bound by `Deref` or `DerefMut`
    /// and `argument` is an `AssertUnwindSafe` of a callable that tracks no caller: generic code
    /// holds it as the `Owning` it calls with the locations a call reports (`crossed`), which
    /// drops what it owns itself. `None` for any other.
    fn asserted_glue<'bound>(
        &self,
        param: &GenericParam,
        mut bounds: impl Iterator<Item = &'bound TraitRef>,
        argument: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Std(StdType::AssertUnwindSafe, held) = argument else {
            return None;
        };
        let function = held.first().filter(|function| {
            matches!(function, Type::Function { .. }) && !crossed::tracks(function)
        })?;
        let asserted = bounds.any(|bound| {
            bound.self_ty == Type::Parameter(param.id.clone())
                && matches!(
                    bound.trait_id,
                    TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
                )
        });
        if !asserted {
            return None;
        }
        let (params, output) = self.called_signature(function)?;
        let parts = self.located_parts(&params, &output, span);
        Some(if self.glue(argument) == Glue::Nothing {
            parts.map(|parts| Runtime::NoGlue.ty(vec![Runtime::Owning.ty(parts)]))
        } else {
            parts.map(|parts| Runtime::OwningGlue.ty(parts))
        })
    }

    /// Reports generic code handed, for a type parameter of `params` that may need to drop its
    /// values, a type of `arguments` with drop glue, which it drops none of, but for a parameter of
    /// `owning`, whose values drop themselves: the runtime's `Owning`, or an iterator or an
    /// iterable generic code drops through its witness.
    pub(crate) fn refuse_glue_but_owning<'param>(
        &self,
        params: impl Iterator<Item = &'param GenericParam>,
        owning: &[GenericParamId],
        arguments: &[Type],
        span: SpanId,
    ) -> Option<()> {
        let types = params.filter(|param| matches!(param.kind, GenericParamKind::Type));
        for (param, argument) in types.zip(arguments) {
            if param.may_need_drop
                && !owning.contains(&param.id)
                && self.glue(argument) != Glue::Nothing
            {
                self.error(
                    span,
                    "rydshift: a glue-free method parameter was not classified as self-owning",
                );
                return None;
            }
        }
        Some(())
    }
}
