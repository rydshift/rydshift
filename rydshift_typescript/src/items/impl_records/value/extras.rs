//! What a record holds beside its methods: the methods of `Error` an impl leaves to the trait, the impl's constants, the
//! glue and records of its associated types, its supertraits' records and a `Copy` impl's clone.

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{Expression as JsExpression, TSType};
use oxc_span::SPAN;
use rydshift_ir::call::{ProofSource, TraitId};
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::calls::records::knots::refers_back;
use crate::calls::records::members::runtime_bound;
use crate::calls::records::supertraits::is_own_record;
use crate::drops::carries_associated_glue;
use crate::items::impl_records::holds_supertraits;
use crate::names::{Positional, value_case};
use crate::runtime::trait_records::TraitMethod;
use crate::types::held_as_runtime_hasher;
use crate::{BoundDictionary, TsCodegen};

use super::associated::own_arguments;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// Adds to `properties` what the record of `implementation` holds beside its methods.
    pub(super) fn record_extras(
        &self,
        implementation: &Impl,
        (trait_ref, record_name): (&TraitRef, &str),
        span: SpanId,
        properties: &mut Vec<(String, JsExpression<'a>)>,
        getters: &mut Vec<(String, TSType<'a>, JsExpression<'a>)>,
    ) -> Option<()> {
        // An error's methods it leaves to the trait are the trait's defaults.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Error) {
            self.error_defaults(&implementation.self_ty, record_name, properties);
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
        // A generic impl's constant may read its parameters, which only its record's factory has.
        let generic = !implementation.generics.params.is_empty();
        let declared = self.index.implementation_of(implementation.symbol);
        for constant in declared.map_or(&[][..], |declared| &declared.associated_constants) {
            let symbol = self.krate.symbols.get(constant.symbol)?;
            let value = if generic {
                self.constant_thunk(constant)
            } else {
                self.symbol(constant.symbol, span)
            };
            properties.push((value_case(&symbol.name), value));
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
            if associated.has_own_generics && carries_associated_glue(trait_ref.trait_id) {
                properties.push((
                    self.associated_drop_member_name(&associated.id)?,
                    self.family_glue_maker(associated),
                ));
            }
            // The records of the bounds a type generic over parameters of its own declares of them
            // are handed past the impl's, to each member of a bound of the type.
            let first = implementation.generics.bounds.len();
            let own = self.associated_own_parameters(trait_ref, associated, first, span)?;
            let constants = || self.own_constant_parameters(&associated.own_params);
            // So are the layouts and codecs the impl's proofs of its bounds need of them, which
            // each use of a bound hands (`Layouts::requirements`, `Layouts::codecs`).
            let written = |ty: &Type| self.associated_value_type(trait_ref, associated, ty);
            let codecs = self.associated_value_codecs(&associated.id, &written);
            let outer_codecs: Vec<_> = codecs
                .iter()
                .map(|(ty, name)| {
                    self.parameter_codecs
                        .borrow_mut()
                        .insert(ty.clone(), name.clone())
                })
                .collect();
            let declaration = self.associated_declaration_of(trait_ref, &associated.id);
            let own_projections_before = declaration
                .filter(|declared| !declared.own_projections.is_empty())
                .map(|declared| {
                    let snapshot = self.projections.snapshot();
                    self.projections.extend(
                        declared.own_projections.iter().map(|equality| {
                            (written(&equality.projection), written(&equality.value))
                        }),
                    );
                    snapshot
                });
            let own_bounds = declaration.map_or(&[][..], |declared| &declared.own_bounds);
            for (place, parameter) in &own {
                let Some(bound) = own_bounds.get(*place) else {
                    continue;
                };
                self.proof_dictionaries.borrow_mut().insert(
                    first.saturating_add(*place),
                    BoundDictionary {
                        name: parameter.name.clone(),
                        trait_id: bound.trait_id,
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
                // A bound the impl proves itself at its own types, as `IxDyn`'s `Smaller` is
                // `IxDyn`, is the record being made, read once it is made.
                if matches!(proof.source, ProofSource::Local(symbol) if symbol == implementation.symbol)
                    && own_arguments(implementation, proof)
                    && own.is_empty()
                    && constants().is_empty()
                {
                    getters.push((
                        self.associated_bound_member_name(&associated.id, bound_index)?,
                        self.record_type(&proof.trait_ref),
                        self.js.ident(record_name),
                    ));
                    continue;
                }
                let mut record = self.trait_record(proof, span)?;
                let mut ty = self.record_type(&proof.trait_ref);
                let from = proof.trait_ref.trait_id;
                // The record of an impl of the crate's holds its supertraits' already, and may be
                // one not yet filled, which a spread would read.
                let local = matches!(proof.source, ProofSource::Local(_));
                let supertraits: Vec<_> = proof
                    .supertraits
                    .iter()
                    .enumerate()
                    .filter(|(_, nested)| {
                        !local
                            && runtime_bound(nested.trait_ref.trait_id)
                            && !is_own_record(from, nested.trait_ref.trait_id)
                    })
                    .collect();
                if !supertraits.is_empty() {
                    let mut named = Vec::new();
                    let mut types = Vec::new();
                    for (index, nested) in supertraits {
                        let name = self.proved_supertrait_member(
                            from,
                            index,
                            nested.trait_ref.trait_id,
                            span,
                        )?;
                        types.push((name.clone(), self.record_type(&nested.trait_ref), true));
                        named.push((name, nested));
                    }
                    ty = self.js.ty_intersection(vec![ty, self.js.ty_object(types)]);
                    let spread = |record| {
                        let members = named
                            .iter()
                            .map(|(name, nested)| {
                                Some((name.clone(), self.trait_record(nested, span)?))
                            })
                            .collect::<Option<Vec<_>>>()?;
                        Some(self.js.object_with_spread(record, members))
                    };
                    // A supertrait's proof that refers back to the bound's is of this record, with
                    // the members spread into it.
                    record = if refers_back(proof) {
                        self.knotted(&proof.trait_ref, ty.clone_in(self.js.allocator()), || {
                            spread(record)
                        })?
                    } else {
                        spread(record)?
                    };
                }
                let mut params = constants();
                params.extend(
                    self.associated_own_parameters(trait_ref, associated, first, span)?
                        .into_iter()
                        .map(|(_, parameter)| parameter),
                );
                // Generic over the type's own parameters, which its records are of.
                let mut own_type_params = Vec::new();
                if let Some(declared) = declaration {
                    params.extend(self.associated_required_parameters(declared, &written));
                    own_type_params.extend(
                        associated
                            .own_params
                            .iter()
                            .filter(|param| matches!(param.kind, GenericParamKind::Type))
                            .map(|param| self.generic_parameter(&param.id)),
                    );
                }
                let self_recursive = params.is_empty()
                    && matches!(proof.source, ProofSource::Local(symbol) if symbol == implementation.symbol);
                let member = self.associated_bound_member_name(&associated.id, bound_index)?;
                // `Try`'s residual is a `Residual` whose family's `Try` is the impl's again: each
                // record reads the other once it is read, typed as its bound says. A bound that
                // calls this impl's own factory at other arguments is lazy for the same reason.
                if matches!(
                    trait_ref.trait_id,
                    TraitId::Std(StdTrait::Try | StdTrait::Residual)
                ) {
                    if !params.is_empty() {
                        record =
                            self.js
                                .typed_arrow_expr(&own_type_params, params, Some(ty), record);
                    } else if !matches!(
                        record,
                        JsExpression::Identifier(_) | JsExpression::StaticMemberExpression(_)
                    ) {
                        record = self.checked_as(record, ty);
                    }
                    getters.push((member, self.std_dictionary_type(&proof.trait_ref), record));
                } else if self_recursive {
                    getters.push((member, ty, record));
                } else {
                    // JSR takes nothing exported by inference, which reads a name alone.
                    if !params.is_empty() {
                        record =
                            self.js
                                .typed_arrow_expr(&own_type_params, params, Some(ty), record);
                    } else if !matches!(
                        record,
                        JsExpression::Identifier(_) | JsExpression::StaticMemberExpression(_)
                    ) {
                        record = self.checked_as(record, ty);
                    }
                    properties.push((member, record));
                }
            }
            if let Some(snapshot) = own_projections_before {
                self.projections.replace(snapshot);
            }
            for (place, _) in &own {
                self.proof_dictionaries
                    .borrow_mut()
                    .remove(&first.saturating_add(*place));
            }
            for ((ty, _), outer) in codecs.into_iter().zip(outer_codecs) {
                let mut held = self.parameter_codecs.borrow_mut();
                match outer {
                    Some(outer) => held.insert(ty, outer),
                    None => held.remove(&ty),
                };
            }
        }
        let declared = self
            .index
            .user_trait(trait_ref.trait_id)
            .into_iter()
            .flat_map(|declaration| {
                (0..declaration.supertraits.len()).map(move |index| (declaration, index))
            })
            .filter(|(declaration, index)| {
                declaration
                    .supertraits
                    .get(*index)
                    .is_some_and(|supertrait| runtime_bound(supertrait.trait_id))
            });
        for (place, (declaration, index)) in declared.enumerate() {
            let member = self.supertrait_member_at(declaration, index, span)?;
            if !holds_supertraits(implementation) {
                properties.push((member, self.js.ident(&Positional::Supertrait.name(place))));
                continue;
            }
            let Some(proof) = declaration
                .supertraits
                .get(index)
                .and_then(|supertrait| {
                    declaration
                        .generics
                        .bounds
                        .iter()
                        .position(|bound| bound == supertrait)
                })
                .and_then(|pos| implementation.trait_bounds.get(pos))
                .and_then(Option::as_ref)
            else {
                self.error(
                    span,
                    "rydshift: an impl's supertrait has no proof among its trait's bounds; this is a bug in rydshift",
                );
                return None;
            };
            let mut record = self.trait_record(proof, span)?;
            if matches!(proof.source, ProofSource::Standard)
                && !matches!(
                    record,
                    JsExpression::Identifier(_) | JsExpression::StaticMemberExpression(_)
                )
            {
                record = self.checked_as(record, self.record_type(&proof.trait_ref));
            }
            if matches!(proof.source, ProofSource::Local(sym)
                if self.krate.symbols.get(sym).is_some_and(|symbol| symbol.module != self.module.id))
            {
                getters.push((member, self.record_type(&proof.trait_ref), record));
            } else {
                properties.push((member, record));
            }
        }
        if trait_ref.trait_id == TraitId::Std(StdTrait::Copy) {
            properties.push((
                TraitMethod::Clone.as_str().to_string(),
                self.copy_record_clone(implementation, span)?,
            ));
        }
        Some(())
    }

    /// The record of an impl of `trait_ref` that holds `properties` and `getters`, which is typed
    /// as a whole where it has a getter: JSR takes nothing exported by inference, which reads none.
    pub(super) fn record_with_getters(
        &self,
        trait_ref: &TraitRef,
        properties: Vec<(String, JsExpression<'a>)>,
        getters: Vec<(String, TSType<'a>, JsExpression<'a>)>,
    ) -> JsExpression<'a> {
        if getters.is_empty() {
            return self.js.object_with_getters(properties, getters);
        }
        let members = getters
            .iter()
            .map(|(name, ty, _)| (name.clone(), ty.clone_in(self.js.allocator()), true))
            .collect();
        let ty = self.js.ty_intersection(vec![
            self.record_type(trait_ref),
            self.js.ty_object(members),
        ]);
        self.checked_as(self.js.object_with_getters(properties, getters), ty)
    }

    /// `expression satisfies ty as ty`.
    fn checked_as(&self, expression: JsExpression<'a>, ty: TSType<'a>) -> JsExpression<'a> {
        let checked = JsExpression::new_ts_satisfies_expression(
            SPAN,
            expression,
            ty.clone_in(self.js.allocator()),
            &self.js,
        );
        JsExpression::new_ts_as_expression(SPAN, checked, ty, &self.js)
    }
}
