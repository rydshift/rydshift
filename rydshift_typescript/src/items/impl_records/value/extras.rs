//! What a record holds beside its methods: the methods of `Error` an impl leaves to the trait, the impl's constants, the
//! glue and records of its associated types, its supertraits' records and a `Copy` impl's clone.

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{Expression as JsExpression, TSType};
use oxc_span::SPAN;
use rydshift_ir::call::{ConstArgument, Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamKind, TraitRef};
use rydshift_ir::item::{AssociatedTypeDeclaration, AssociatedTypeValue, Impl};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use crate::calls::records::knots::refers_back;
use crate::calls::records::members::runtime_bound;
use crate::calls::records::supertraits::is_own_record;
use crate::drops::carries_associated_glue;
use crate::items::impl_records::holds_supertraits;
use crate::items::substitutions::{substitute_trait_ref, substitute_trait_type};
use crate::js::Param as JsParam;
use crate::names::{Positional, value_case};
use crate::runtime::trait_records::TraitMethod;
use crate::types::held_as_runtime_hasher;
use crate::{BoundDictionary, TsCodegen};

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
            let own = self.associated_own_parameters(trait_ref, &associated.id, first, span)?;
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
            let own_bounds = self
                .associated_declaration_of(trait_ref, &associated.id)
                .map_or(&[][..], |declaration| &declaration.own_bounds);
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
                let mut params: Vec<_> = self
                    .associated_own_parameters(trait_ref, &associated.id, first, span)?
                    .into_iter()
                    .map(|(_, parameter)| parameter)
                    .collect();
                // Generic over the type's own parameters, which its records are of.
                let mut own = Vec::new();
                if let Some(declaration) = self.associated_declaration_of(trait_ref, &associated.id)
                {
                    params.extend(self.associated_required_parameters(declaration, &written));
                    own.extend(
                        declaration
                            .own_params
                            .iter()
                            .filter(|param| matches!(param.kind, GenericParamKind::Type))
                            .map(|param| self.generic_parameter(&param.id)),
                    );
                }
                // JSR takes nothing exported by inference, which reads a name alone.
                if !params.is_empty() {
                    record = self.js.typed_arrow_expr(&own, params, Some(ty), record);
                } else if !matches!(
                    record,
                    JsExpression::Identifier(_) | JsExpression::StaticMemberExpression(_)
                ) {
                    record = self.checked_as(record, ty);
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
            let record = if holds_supertraits(implementation) {
                // The proof of the bound the supertrait is, among those the trait declares.
                let proof = declaration
                    .supertraits
                    .get(index)
                    .and_then(|supertrait| {
                        declaration
                            .generics
                            .bounds
                            .iter()
                            .position(|bound| bound == supertrait)
                    })
                    .and_then(|position| implementation.trait_bounds.get(position))
                    .and_then(Option::as_ref);
                let Some(proof) = proof else {
                    self.error(
                        span,
                        "rydshift: an impl's supertrait has no proof among its trait's bounds; this is a bug in rydshift",
                    );
                    return None;
                };
                self.trait_record(proof, span)?
            } else {
                self.js.ident(&Positional::Supertrait.name(place))
            };
            properties.push((self.supertrait_member_at(declaration, index, span)?, record));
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

    /// The declaration of the associated type `id` of `trait_ref`'s trait, where it is a trait of
    /// the crate's.
    fn associated_declaration_of(
        &self,
        trait_ref: &TraitRef,
        id: &AssociatedTypeId,
    ) -> Option<&'ir AssociatedTypeDeclaration> {
        self.index
            .user_trait(trait_ref.trait_id)?
            .associated_types
            .iter()
            .find(|declared| declared.id == *id)
    }

    /// `ty`, of the generics of the declaration of `value`'s associated type, as the record of
    /// the impl of `trait_ref` writes it where it gives the type its value: the trait's parameters
    /// as the impl gives them, the type's own as the impl's value names them.
    fn associated_value_type(
        &self,
        trait_ref: &TraitRef,
        value: &AssociatedTypeValue,
        ty: &Type,
    ) -> Type {
        let Some(trait_item) = self.index.user_trait(trait_ref.trait_id) else {
            return ty.clone();
        };
        let Some(declaration) = self.associated_declaration_of(trait_ref, &value.id) else {
            return ty.clone();
        };
        let own = ty.with_arguments(&|parameter| {
            let position = declaration
                .own_params
                .iter()
                .position(|declared| declared.id == *parameter)?;
            value.own_params.get(position).map(GenericParam::argument)
        });
        substitute_trait_type(&own, trait_item, trait_ref)
    }

    /// The codec each use of a bound of the associated type `id` hands the record's member of it,
    /// with the type it is of as `written` writes it and the parameter it is handed as.
    fn associated_value_codecs(
        &self,
        id: &AssociatedTypeId,
        written: &dyn Fn(&Type) -> Type,
    ) -> Vec<(Type, String)> {
        let AssociatedTypeId::User(symbol) = id else {
            return Vec::new();
        };
        self.krate
            .layouts_of(symbol.krate)
            .map(|layouts| layouts.codecs(*symbol).to_vec())
            .unwrap_or_default()
            .iter()
            .enumerate()
            .map(|(index, ty)| (written(ty), Positional::RequiredCodec.name(index)))
            .collect()
    }

    /// What makes the glue of `associated`, the type an impl gives an associated type generic
    /// over parameters of its own, of the glue of each type it is given: undefined where the type
    /// it is at them needs none.
    fn family_glue_maker(&self, associated: &AssociatedTypeValue) -> JsExpression<'a> {
        let own: Vec<&GenericParam> = associated
            .own_params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .collect();
        let names: Vec<String> = own
            .iter()
            .map(|_| self.names.borrow_mut().fresh("drop"))
            .collect();
        let before = self.parameter_glue.borrow().clone();
        self.parameter_glue.borrow_mut().extend(
            own.iter()
                .zip(&names)
                .map(|(param, name)| (Type::Parameter(param.id.clone()), name.clone())),
        );
        let glue = self.drop_function(&associated.ty);
        *self.parameter_glue.borrow_mut() = before;
        let params = own
            .iter()
            .zip(names)
            .map(|(param, name)| JsParam {
                name,
                ty: Some(self.value_glue_type(&Type::Parameter(param.id.clone()))),
                optional: true,
            })
            .collect();
        let type_params: Vec<String> = own
            .iter()
            .map(|param| self.generic_parameter(&param.id))
            .collect();
        let made = self.js.ty_union(vec![
            self.value_glue_type(&associated.ty),
            self.js.ty_undefined(),
        ]);
        self.js.typed_arrow_expr(
            &type_params,
            params,
            Some(made),
            glue.unwrap_or_else(|| self.js.undefined()),
        )
    }
}

/// Whether `proof`, of an impl, is at that impl's own parameters, its types and its constants:
/// the impl itself as rustc selects it at its own generics.
fn own_arguments(implementation: &Impl, proof: &Proof) -> bool {
    let params = &implementation.generics.params;
    let types = params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Type));
    let constants = params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Const(_)));
    types.clone().count() == proof.type_arguments.len()
        && constants.clone().count() == proof.const_arguments.len()
        && types.zip(&proof.type_arguments).all(
            |(param, argument)| matches!(argument, Type::Parameter(held) if *held == param.id),
        )
        && constants.zip(&proof.const_arguments).all(|(param, argument)| {
            matches!(argument, ConstArgument::Parameter(held) if *held == param.id)
        })
}
