//! A type parameter of a function's own that it bounds as an iterator of what it takes as a
//! function, `I: Iterator<Item = F>`, handed an iterator of the standard library's of what the
//! caller holds otherwise: the iterator crosses as one of its class of the runtime's, of items
//! crossed as they are given (`crossed/iterators.rs`), and the witness of the bound and the glue
//! of the parameter the call hands are that class's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, GenericParamId, Generics, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::crossed::Instantiation;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Type as SwiftType};
use crate::types::yielded;

/// A parameter a call hands a crossed iterator for.
pub(crate) struct Iterated {
    pub(crate) param: GenericParamId,
    /// The iterator as the callee names it: the caller's, of the item its bound names.
    pub(crate) declared: Type,
    /// The witness of the bound of the crossed iterator, and the glue that drops it.
    witness: SwiftType,
    glue: SwiftType,
}

/// What `bound`, of a function's own generics `own`, binds the item of, where it bounds a type
/// parameter by `Iterator`.
fn bound_item<'own>(bound: &TraitRef, own: &'own Generics) -> Option<(&'own Type, GenericParamId)> {
    let (TraitId::Std(StdTrait::Iterator), Type::Parameter(param)) =
        (bound.trait_id, &bound.self_ty)
    else {
        return None;
    };
    own.projections
        .iter()
        .find(|equality| {
            matches!(&equality.projection, Type::Projection { trait_ref, associated }
                if trait_ref.trait_id == bound.trait_id
                    && trait_ref.self_ty == bound.self_ty
                    && *associated == AssociatedTypeId::Std(StdAssociatedType::Item))
        })
        .map(|equality| (&equality.value, param.clone()))
}

impl SwiftCodegen<'_> {
    /// Each type parameter of `own`, a function's own generics, that it bounds as an iterator of
    /// what the call, `instantiation`, holds otherwise, where the call hands an iterator of the
    /// standard library's for it.
    pub(super) fn iterated_params(
        &self,
        own: &Generics,
        instantiation: &Instantiation,
        span: SpanId,
    ) -> Option<Vec<Iterated>> {
        let mut iterated = Vec::new();
        for bound in &own.bounds {
            let Some((item, param)) = bound_item(bound, own) else {
                continue;
            };
            if !self.held_otherwise(item, instantiation) {
                continue;
            }
            let handed = instantiation.instantiated(&Type::Parameter(param.clone()));
            if !matches!(handed, Type::Std(..))
                || yielded(&handed).is_none()
                || self.iterator_class(&handed).is_none()
            {
                continue;
            }
            // The caller's iterator of the item the bound names, which crosses item by item.
            let caller_item = instantiation.instantiated(item);
            let declared = handed.replaced(&|part| (*part == caller_item).then(|| item.clone()));
            if declared == handed {
                continue;
            }
            let witness = Runtime::IteratingAs.ty(vec![
                self.callee_type(item, instantiation, span)?,
                self.callee_type(&declared, instantiation, span)?,
            ]);
            iterated.push(Iterated {
                param,
                declared,
                glue: Runtime::IteratedGlue.ty(vec![witness.clone()]),
                witness,
            });
        }
        Some(iterated)
    }

    /// `witnesses`, those a call hands for `bounds`, each a crossed iterator's where it is of a
    /// parameter's `Iterator` bound among `iterated`.
    pub(crate) fn crossed_iterator_witnesses(
        &self,
        iterated: &[Iterated],
        bounds: &[&TraitRef],
        witnesses: &mut [SwiftExpression],
    ) {
        let handed: Vec<&&TraitRef> = bounds
            .iter()
            .filter(|bound| self.proof_bearing(bound) && self.witnessed(bound))
            .collect();
        for (position, bound) in handed.into_iter().enumerate() {
            let Some(crossed) = iterated.iter().find(|crossed| {
                bound.trait_id == TraitId::Std(StdTrait::Iterator)
                    && bound.self_ty == Type::Parameter(crossed.param.clone())
            }) else {
                continue;
            };
            if let Some(witness) = witnesses.get_mut(position) {
                *witness = SwiftExpression::Metatype(crossed.witness.clone());
            }
        }
    }

    /// `glues`, those a call hands for `params` held to `bounds`, each a crossed iterator's where
    /// it is of a parameter among `iterated`, which `param_of` names a parameter of `params` of.
    pub(crate) fn crossed_iterator_glues<'param, 'bound>(
        &self,
        iterated: &[Iterated],
        params: impl Iterator<Item = &'param GenericParam>,
        bounds: impl Iterator<Item = &'bound TraitRef> + Clone,
        param_of: impl Fn(&GenericParamId) -> Option<GenericParamId>,
        glues: &mut [SwiftExpression],
    ) {
        for (position, param) in self.dropped_params(params, bounds).into_iter().enumerate() {
            let Some(crossed) = iterated
                .iter()
                .find(|crossed| param_of(&crossed.param).as_ref() == Some(&param.id))
            else {
                continue;
            };
            if let Some(glue) = glues.get_mut(position) {
                *glue = SwiftExpression::Metatype(crossed.glue.clone());
            }
        }
    }
}
