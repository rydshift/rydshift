//! The members a dictionary holds of a trait's associated types, and a standard trait's dictionary.

use oxc_ast::ast::{TSSignature, TSType};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::generics::{GenericArgument, GenericParam, GenericParamKind, TraitRef};
use rydshift_ir::item::AssociatedTypeDeclaration;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::super::super::TsCodegen;
use super::super::super::drops::carries_associated_glue;
use super::super::super::js::{Param as JsParam, TypeParam};
use super::super::super::names::Positional;
use super::super::super::naming::associated_bound_member;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::types::held_as_runtime_hasher;
use crate::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// `Name_drop?: (value: T) => void`: the member of a record of `bound` that holds the drop
    /// glue of the associated type `T`.
    pub(crate) fn associated_drop_signature(
        &self,
        bound: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<TSSignature<'a>> {
        let projection = Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: associated.clone(),
        };
        // A slice is never held by value, so nothing drops one.
        if let Some(Type::Slice(_)) = self.fixed_projection(&projection) {
            return None;
        }
        // What a `BuildHasher` makes is the runtime's hasher, which its glue drops, whatever
        // type the bound fixes.
        let glue = if held_as_runtime_hasher(&projection) {
            self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.runtime_type(RuntimeType::Hasher)),
                    optional: false,
                }],
                self.js.ty_void(),
            )
        } else {
            self.value_glue_type(&projection)
        };
        Some(
            self.js
                .optional_property_signature(&self.associated_drop_member_name(associated)?, glue),
        )
    }

    /// The parameters that take what a use of an associated type gives each constant of `own`, its
    /// own parameters.
    pub(crate) fn own_constant_parameters(&self, own: &[GenericParam]) -> Vec<JsParam<'a>> {
        own.iter()
            .filter_map(|param| match &param.kind {
                GenericParamKind::Const(ty) => Some(JsParam {
                    name: self.const_parameter(&param.id),
                    ty: Some(self.compile_type(ty)),
                    optional: false,
                }),
                GenericParamKind::Type => None,
            })
            .collect()
    }

    /// `Name_drop?: <U>(drop0?: (value: U) => void) => ((value: T<U>) => void) | undefined`: the
    /// member of a record of `bound` that makes the drop glue of `declaration`, an associated
    /// type generic over parameters of its own, of the glue of each type it is given.
    pub(crate) fn associated_family_drop_signature(
        &self,
        bound: &TraitRef,
        declaration: &AssociatedTypeDeclaration,
    ) -> Option<TSSignature<'a>> {
        let mut projected = bound.clone();
        projected.arguments.extend(
            declaration
                .own_params
                .iter()
                .map(|param| match &param.kind {
                    GenericParamKind::Type => {
                        GenericArgument::Type(Type::Parameter(param.id.clone()))
                    }
                    GenericParamKind::Const(_) => {
                        GenericArgument::Const(ConstArgument::Parameter(param.id.clone()))
                    }
                }),
        );
        let projection = Type::Projection {
            trait_ref: Box::new(projected),
            associated: declaration.id.clone(),
        };
        let own: Vec<&GenericParam> = declaration
            .own_params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .collect();
        let mut params = self.own_constant_parameters(&declaration.own_params);
        params.extend(own.iter().enumerate().map(|(index, param)| JsParam {
            name: Positional::Drop.name(index),
            ty: Some(self.value_glue_type(&Type::Parameter(param.id.clone()))),
            optional: true,
        }));
        let made = self.js.ty_union(vec![
            self.value_glue_type(&projection),
            self.js.ty_undefined(),
        ]);
        let type_params: Vec<String> = own
            .iter()
            .map(|param| self.generic_parameter(&param.id))
            .collect();
        Some(
            self.js.optional_property_signature(
                &self.associated_drop_member_name(&declaration.id)?,
                self.js
                    .ty_generic_function(TypeParam::unconstrained(&type_params), params, made),
            ),
        )
    }

    /// `(value: T) => void`: the type of the glue of a value of `ty`.
    pub(crate) fn value_glue_type(&self, ty: &Type) -> TSType<'a> {
        self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            }],
            self.js.ty_void(),
        )
    }

    /// The dictionary parameters a record's member of a bound of `declaration`, a type generic
    /// over parameters of its own, takes of the bounds it declares of them, each with its place
    /// among those bounds, the parameter's index `first` past it, and each bound as `at` writes it.
    /// None where it declares none with a dictionary, and the member is the record itself.
    pub(crate) fn associated_own_dictionaries(
        &self,
        declaration: &AssociatedTypeDeclaration,
        first: usize,
        at: &dyn Fn(&TraitRef) -> TraitRef,
        at_type: &dyn Fn(&Type) -> Type,
    ) -> Vec<(usize, JsParam<'a>)> {
        let before = (!declaration.own_projections.is_empty()).then(|| {
            let snapshot = self.projections.snapshot();
            self.projections.extend(
                declaration
                    .own_projections
                    .iter()
                    .map(|equality| (at_type(&equality.projection), at_type(&equality.value))),
            );
            snapshot
        });
        let params = declaration
            .own_bounds
            .iter()
            .enumerate()
            .filter(|(_, bound)| Self::has_bound_dictionary(bound))
            .filter_map(|(place, bound)| {
                let parameter = self.dictionary_parameter(first.checked_add(place)?, &at(bound))?;
                Some((place, parameter))
            })
            .collect();
        if let Some(snapshot) = before {
            self.projections.replace(snapshot);
        }
        params
    }

    /// The parameters a record's member of a bound of `declaration`, a type generic over
    /// parameters of its own, takes past its dictionaries for what each use of the bound hands of
    /// the layouts and the codecs the impl's proofs of the type's bounds need of those parameters
    /// (`Layouts::requirements`, `Layouts::codecs`), each codec's type as `at` writes it.
    pub(crate) fn associated_required_parameters(
        &self,
        declaration: &AssociatedTypeDeclaration,
        at: &dyn Fn(&Type) -> Type,
    ) -> Vec<JsParam<'a>> {
        let AssociatedTypeId::User(symbol) = declaration.id else {
            return Vec::new();
        };
        let mut params = self.bind_required(&self.required_layouts(symbol));
        params.extend(self.required_codecs(symbol, at));
        params
    }

    /// Whether a record's member of a bound of `declaration` is a function of what a use of the
    /// bound hands: its own constants, the records of the bounds it declares of its own parameters, and the layouts
    /// and codecs the impl's proofs need of them.
    pub(crate) fn associated_member_handed(&self, declaration: &AssociatedTypeDeclaration) -> bool {
        declaration
            .own_params
            .iter()
            .any(|param| matches!(param.kind, GenericParamKind::Const(_)))
            || !self
                .associated_own_dictionaries(declaration, 0, &Clone::clone, &Clone::clone)
                .is_empty()
            || !self
                .associated_required_parameters(declaration, &Clone::clone)
                .is_empty()
    }

    pub(crate) fn associated_bound_member_name(
        &self,
        associated: &AssociatedTypeId,
        bound_index: usize,
    ) -> Option<String> {
        let name = match associated {
            AssociatedTypeId::User(symbol) => self.krate.symbols.get(*symbol)?.name.as_str(),
            AssociatedTypeId::Std(associated) => associated.as_str(),
        };
        Some(associated_bound_member(name, bound_index))
    }

    /// The type of the record of a standard trait: its methods, and the glue of each
    /// associated type they hand out, where that type has some.
    pub(crate) fn std_dictionary_type(&self, bound: &TraitRef) -> TSType<'a> {
        let record = self.std_record_type(bound);
        if !carries_associated_glue(bound.trait_id) {
            return record;
        }
        let drops: Vec<_> = self
            .dictionary_projections(bound)
            .iter()
            .filter_map(|projection| {
                let Type::Projection { associated, .. } = projection else {
                    return None;
                };
                self.associated_drop_signature(bound, associated)
            })
            .collect();
        if drops.is_empty() {
            record
        } else {
            self.js
                .ty_intersection(vec![record, self.js.ty_literal(drops)])
        }
    }
}
