//! The interfaces of a trait's types, and of what an impl gives them.

use oxc_ast::ast::Statement;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::TypeParam;
use super::super::super::names::Positional;
use super::super::super::naming::records::RecordForm;
use super::super::substitutions::{substitute_trait_ref, substitute_trait_type};
use super::object::TypesArgument;
use super::{NESTED, TypesBase, TypesObject, nested_member, projection_member};

impl<'a> TsCodegen<'_, 'a> {
    /// `TraitNested`, a member for the `Types` of the bound of each nested pair of `trait_item`,
    /// and `TraitTypes`, those and a member for each of its projections, where its records are
    /// written with associated types: a trait that bounds an associated type by it names them.
    pub(crate) fn types_interfaces(&self, trait_item: &Trait) -> Vec<Statement<'a>> {
        if !self.has_types(TraitId::User(trait_item.symbol)) {
            return Vec::new();
        }
        let Some(names) = self.naming.records.get(&trait_item.symbol) else {
            return Vec::new();
        };
        let types = self.trait_types(trait_item);
        let mut statements = Vec::new();
        let nested = !types.nested.is_empty();
        if nested {
            statements.push(
                self.js.interface_decl(
                    names.get(RecordForm::Nested),
                    true,
                    Vec::new(),
                    None,
                    types
                        .nested
                        .iter()
                        .enumerate()
                        .map(|(index, pair)| {
                            self.js.property_signature(
                                &nested_member(index),
                                self.trait_interface(pair.bound.trait_id, RecordForm::Types),
                                true,
                            )
                        })
                        .collect(),
                ),
            );
        }
        statements.push(
            self.js.interface_decl(
                names.get(RecordForm::Types),
                true,
                Vec::new(),
                None,
                (0..types.projections.len())
                    .map(|index| {
                        self.js.property_signature(
                            &projection_member(index),
                            self.js.ty_unknown(),
                            true,
                        )
                    })
                    .chain(nested.then(|| {
                        self.js.property_signature(
                            NESTED,
                            self.js.ty_ref(names.get(RecordForm::Nested), Vec::new()),
                            true,
                        )
                    }))
                    .collect(),
            ),
        );
        statements
    }

    /// The interface of what `implementation`, an impl of `trait_ref`, gives the projections and
    /// the nested pairs of its trait, where the trait has nested pairs: generic over the impl's
    /// type parameters and the `Types` of each of its bounds that has a parameter of its own.
    /// What is known of the impl's associated types is bound (`bind_impl_projections`).
    pub(crate) fn impl_types_interface(
        &self,
        implementation: &Impl,
        trait_ref: &TraitRef,
    ) -> Vec<Statement<'a>> {
        let Some(declaration) = self.index.user_trait(trait_ref.trait_id) else {
            return Vec::new();
        };
        let types = self.trait_types(declaration);
        let (false, Some(name), Some(span)) = (
            types.nested.is_empty(),
            self.naming.impl_types.get(&implementation.symbol),
            self.symbol_span(implementation.symbol),
        ) else {
            return Vec::new();
        };
        let before = self.types.scope.take();
        let mut type_params: Vec<TypeParam<'a>> = implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| TypeParam {
                name: self.generic_parameter(&param.id),
                constraint: None,
                default: None,
            })
            .collect();
        let mut arguments: Vec<TypesArgument> = implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| TypesArgument::Type(Type::Parameter(param.id.clone())))
            .collect();
        for (index, bound) in self
            .interface_bounds(&implementation.generics.bounds)
            .into_iter()
            .enumerate()
        {
            let parameter = Positional::Nested.name(index);
            type_params.push(TypeParam {
                name: parameter.clone(),
                constraint: Some(self.trait_interface(bound.trait_id, RecordForm::Types)),
                default: None,
            });
            let object = TypesObject::Named {
                base: TypesBase::Parameter(parameter),
                path: Vec::new(),
            };
            self.bind_types(bound, object.clone());
            arguments.push(TypesArgument::Object(object));
        }
        self.bind_types(
            trait_ref,
            TypesObject::Named {
                base: TypesBase::Impl {
                    symbol: implementation.symbol,
                    arguments,
                },
                path: Vec::new(),
            },
        );
        self.bind_proved_types(implementation);
        let mut members: Vec<_> = types
            .projections
            .iter()
            .enumerate()
            .map(|(index, projection)| {
                self.js.property_signature(
                    &projection_member(index),
                    self.compile_type(&substitute_trait_type(projection, declaration, trait_ref)),
                    true,
                )
            })
            .collect();
        let nested: Vec<_> = types
            .nested
            .iter()
            .enumerate()
            .map(|(index, pair)| {
                let bound = substitute_trait_ref(&pair.bound, declaration, trait_ref);
                let ty = match self.types_object(&bound) {
                    Some(object) => self.types_object_type(&object),
                    None => {
                        self.error(
                            span,
                            "rydshift: the associated types of an associated type this impl gives are not known; this is a bug in rydshift",
                        );
                        self.js.ty_never()
                    }
                };
                (nested_member(index), ty, true)
            })
            .collect();
        members.push(
            self.js
                .property_signature(NESTED, self.js.ty_object(nested), true),
        );
        let heritage = match trait_ref.trait_id {
            TraitId::User(symbol) => Some(self.record_name(symbol, RecordForm::Types, span)),
            TraitId::Std(_) => None,
        };
        let statement =
            self.js
                .interface_decl(name, true, type_params, heritage.as_deref(), members);
        self.types.scope.replace(before);
        vec![statement]
    }

    /// Holds the object of the types of each bound the impl's proofs prove, of its trait's own
    /// bounds and of the bounds of the associated types it gives, whose nested pairs those are.
    pub(crate) fn bind_proved_types(&self, implementation: &Impl) {
        for proof in implementation
            .trait_bounds
            .iter()
            .flatten()
            .chain(
                implementation
                    .associated_types
                    .iter()
                    .flat_map(|associated| &associated.proofs),
            )
            .filter(|proof| self.typed_bound(&proof.trait_ref))
        {
            if let Some(object) = self.proof_types_object(proof) {
                self.bind_types(&proof.trait_ref, object);
            }
        }
    }

    /// Holds, for the record of `implementation`, an impl of `trait_ref`, the object of the types
    /// of what it gives and of what its proofs prove, beside those of its bounds
    /// (`bind_own_projections`).
    pub(crate) fn bind_impl_types(&self, implementation: &Impl, trait_ref: &TraitRef) {
        if self.typed_bound(trait_ref) {
            let own: Vec<Type> = implementation
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| Type::Parameter(param.id.clone()))
                .collect();
            if let Some(object) = self.impl_types_object(implementation, &own, &[]) {
                self.bind_types(trait_ref, object);
            }
        }
        self.bind_proved_types(implementation);
    }
}
