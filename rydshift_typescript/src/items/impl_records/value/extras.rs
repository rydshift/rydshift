//! What a record holds beside its methods: an error's absent source, the impl's constants, the
//! glue and records of its associated types, its supertraits' records and a `Copy` impl's clone.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use crate::calls::records::members::runtime_bound;
use crate::drops::carries_associated_glue;
use crate::items::substitutions::substitute_trait_ref;
use crate::js::Param as JsParam;
use crate::names::{Positional, value_case};
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;
use crate::types::held_as_runtime_hasher;
use crate::{BoundDictionary, TsCodegen};

impl<'a> TsCodegen<'_, 'a> {
    /// Adds to `properties` what the record of `implementation` holds beside its methods.
    pub(super) fn record_extras(
        &self,
        implementation: &Impl,
        trait_ref: &TraitRef,
        runtime_supertraits: &[&TraitRef],
        span: SpanId,
        properties: &mut Vec<(String, JsExpression<'a>)>,
        getters: &mut Vec<(String, TSType<'a>, JsExpression<'a>)>,
    ) -> Option<()> {
        // An error has no source where its impl of `Error` does not give one.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Error)
            && !properties
                .iter()
                .any(|(name, _)| name == TraitMethod::Source.as_str())
        {
            let param = JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&Type::Reference {
                    mutable: false,
                    pointee: Box::new(implementation.self_ty.clone()),
                })),
                optional: false,
            };
            properties.push((
                TraitMethod::Source.as_str().to_string(),
                self.js.arrow_expr(vec![param], self.js.null()),
            ));
        }

        // A `Try` is made of its residual by its `FromResidual` of it, which `Try` requires.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Try) {
            let from_residual = implementation
                .trait_bounds
                .iter()
                .flatten()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::FromResidual));
            let Some(from_residual) = from_residual else {
                self.error(
                    span,
                    "rydshift: an impl of `Try` without the proof of its `FromResidual`",
                );
                return None;
            };
            let record = self.trait_record(from_residual, span)?;
            properties.push((
                "fromResidual".to_string(),
                self.js.member(record, "fromResidual"),
            ));
        }
        for constant in &implementation.associated_constants {
            let symbol = self.krate.symbols.get(constant.symbol)?;
            properties.push((value_case(&symbol.name), self.symbol(constant.symbol, span)));
        }
        for associated in &implementation.associated_types {
            if !associated.has_own_generics
                && carries_associated_glue(trait_ref.trait_id)
                && let Some(glue) = self.drop_function(&associated.ty)
            {
                let projection = Type::Projection {
                    trait_ref: Box::new(trait_ref.clone()),
                    associated: associated.id.clone(),
                };
                let glue = if held_as_runtime_hasher(&projection) {
                    self.hasher_glue(glue, &associated.ty)
                } else {
                    glue
                };
                properties.push((self.associated_drop_member_name(&associated.id)?, glue));
            }
            // The records of the bounds a type generic over parameters of its own declares of them
            // are handed past the impl's, to each member of a bound of the type.
            let first = implementation.generics.bounds.len();
            let own = self.associated_own_parameters(trait_ref, &associated.id, first, span)?;
            for (place, parameter) in &own {
                self.proof_dictionaries.borrow_mut().insert(
                    first.saturating_add(*place),
                    BoundDictionary {
                        name: parameter.name.clone(),
                    },
                );
            }
            for (bound_index, proof) in associated.proofs.iter().enumerate() {
                // Generic code holds a hasher as the runtime's, so nothing reads the record of
                // an associated type's `Hasher`.
                if !runtime_bound(proof.trait_ref.trait_id)
                    || proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher)
                {
                    continue;
                }
                let mut record = self.trait_record(proof, span)?;
                let supertraits = proof
                    .supertraits
                    .iter()
                    .filter(|nested| runtime_bound(nested.trait_ref.trait_id))
                    // A `Try` record holds its `FromResidual`'s member itself.
                    .filter(|nested| {
                        !(proof.trait_ref.trait_id == TraitId::Std(StdTrait::Try)
                            && nested.trait_ref.trait_id == TraitId::Std(StdTrait::FromResidual))
                    })
                    .map(|nested| {
                        Some((
                            self.trait_record_member(nested.trait_ref.trait_id, span)?,
                            self.trait_record(nested, span)?,
                        ))
                    })
                    .collect::<Option<Vec<_>>>()?;
                if !supertraits.is_empty() {
                    record = self.js.object_with_spread(record, supertraits);
                }
                if !own.is_empty() {
                    let params = self
                        .associated_own_parameters(trait_ref, &associated.id, first, span)?
                        .into_iter()
                        .map(|(_, parameter)| parameter)
                        .collect();
                    record = self.js.arrow_expr(params, record);
                }
                let member = self.associated_bound_member_name(&associated.id, bound_index)?;
                // `Try`'s residual is a `Residual` whose family's `Try` is the impl's again: each
                // record reads the other once it is read, typed as its bound says.
                if matches!(
                    trait_ref.trait_id,
                    TraitId::Std(StdTrait::Try | StdTrait::Residual)
                ) {
                    getters.push((member, self.std_dictionary_type(&proof.trait_ref), record));
                } else {
                    properties.push((member, record));
                }
            }
            for (place, _) in &own {
                self.proof_dictionaries
                    .borrow_mut()
                    .remove(&first.saturating_add(*place));
            }
        }
        for (index, supertrait) in runtime_supertraits.iter().enumerate() {
            properties.push((
                self.trait_record_member(supertrait.trait_id, span)?,
                self.js.ident(&Positional::Supertrait.name(index)),
            ));
        }
        if trait_ref.trait_id == TraitId::Std(StdTrait::Copy) {
            properties.push((
                TraitMethod::Clone.as_str().to_string(),
                self.copy_record_clone(implementation, span)?,
            ));
        }
        Some(())
    }

    /// The dictionary parameters each record's member of a bound of the associated type `id` of
    /// `trait_ref`'s trait takes of the bounds the type declares of its own parameters, at the
    /// impl, the first `first` past the impl's: none for a standard trait's, which declares no
    /// type generic over parameters of its own.
    fn associated_own_parameters(
        &self,
        trait_ref: &TraitRef,
        id: &AssociatedTypeId,
        first: usize,
        span: SpanId,
    ) -> Option<Vec<(usize, JsParam<'a>)>> {
        if let TraitId::Std(_) = trait_ref.trait_id {
            return Some(Vec::new());
        }
        let Some(trait_item) = self.index.user_trait(trait_ref.trait_id) else {
            self.error(span, "rydshift: an impl of a trait the crate does not have");
            return None;
        };
        let Some(declaration) = trait_item
            .associated_types
            .iter()
            .find(|declared| declared.id == *id)
        else {
            self.error(
                span,
                "rydshift: an impl's associated type its trait does not declare",
            );
            return None;
        };
        Some(
            self.associated_own_dictionaries(declaration, first, &|bound| {
                substitute_trait_ref(bound, trait_item, trait_ref)
            }),
        )
    }
}
