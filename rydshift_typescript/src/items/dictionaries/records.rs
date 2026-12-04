//! A trait's record types, declared once in its module and named wherever a record of it is
//! handed. Written out where it is used, a record's type repeats the record of every trait its
//! generic methods, supertraits and associated types are bound by, and theirs in turn, which
//! multiplies with every trait a family of traits names; named, each is written once.

use std::collections::HashMap;
use std::rc::Rc;

use oxc_ast::ast::{Statement, TSType};
use rydshift_ir::call::{ConstArgument, TraitId};
use rydshift_ir::generics::{GenericArgument, GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::TypeParam;
use super::super::super::names::Positional;
use super::super::super::naming::RecordForm;
use super::super::super::runtime::types::RuntimeType;
use super::super::super::types::held_as_runtime_hasher;
use super::super::projections::collect_projections;
use super::super::substitutions::substitute_trait_type;

/// Whether a trait object of `trait_item` can be made: each of its generic methods requires
/// `Self: Sized`, so an object's record is the trait's without them.
pub(super) fn dyn_compatible(trait_item: &Trait) -> bool {
    trait_item.methods.iter().all(|method| {
        let generic_method = method
            .generics
            .params
            .iter()
            .any(|parameter| matches!(parameter.kind, GenericParamKind::Type));
        !generic_method
            || method.generics.bounds.iter().any(|candidate| {
                candidate.trait_id == TraitId::Std(StdTrait::Sized)
                    && matches!(&candidate.self_ty, Type::Parameter(parameter) if parameter.is_self)
            })
    })
}

/// The bound of `trait_item` at its own parameters, `Self` among them: what its record types are
/// written at.
fn own_bound(trait_item: &Trait) -> Option<TraitRef> {
    let self_ty = trait_item
        .generics
        .params
        .iter()
        .find(|param| param.id.is_self)
        .map(|param| Type::Parameter(param.id.clone()))?;
    let arguments = trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .map(|param| match &param.kind {
            GenericParamKind::Type => GenericArgument::Type(Type::Parameter(param.id.clone())),
            GenericParamKind::Const(_) => {
                GenericArgument::Const(ConstArgument::Parameter(param.id.clone()))
            }
        })
        .collect();
    Some(TraitRef {
        trait_id: TraitId::User(trait_item.symbol),
        self_ty,
        arguments,
    })
}

impl<'a> TsCodegen<'_, 'a> {
    /// The projections of its own parameters a record of `trait_item` is written with, which its
    /// record types are generic over after those parameters, each as TypeScript tells it apart:
    /// what a record of a bound of the trait is written with (`record_projections`), and what its
    /// methods and constants name, but for what the trait itself declares equal to a type. The
    /// order is the projections' own, so every module and crate that names a record type gives
    /// its arguments in the order it is declared with.
    pub(super) fn record_parameters(&self, trait_item: &Trait) -> Rc<Vec<Type>> {
        if let Some(known) = self.record_parameters.borrow().get(&trait_item.symbol) {
            return Rc::clone(known);
        }
        let mut found = own_bound(trait_item)
            .map(|bound| self.record_projections(&bound))
            .unwrap_or_default();
        for method in &trait_item.methods {
            for ty in method.params.iter().chain(std::iter::once(&method.output)) {
                collect_projections(ty, &mut found);
            }
        }
        for constant in &trait_item.associated_constants {
            collect_projections(&constant.ty, &mut found);
        }
        let own: Vec<&GenericParamId> = trait_item
            .generics
            .params
            .iter()
            .map(|param| &param.id)
            .collect();
        let declared: Vec<Type> = trait_item
            .generics
            .projections
            .iter()
            .map(|equality| self.projection_key(&equality.projection))
            .collect();
        let mut keys: Vec<Type> = found
            .iter()
            .filter(|projection| !held_as_runtime_hasher(projection))
            .map(|projection| self.projection_key(projection))
            .filter(|key| {
                let mut mentioned = Vec::new();
                key.collect_parameters(&mut mentioned);
                !mentioned.is_empty()
                    && mentioned.iter().all(|parameter| own.contains(&parameter))
                    && !declared.contains(key)
            })
            .collect();
        keys.sort_by_key(|key| format!("{key:?}"));
        keys.dedup();
        let keys = Rc::new(keys);
        self.record_parameters
            .borrow_mut()
            .insert(trait_item.symbol, Rc::clone(&keys));
        keys
    }

    /// `export type TraitRecord<Self, ...> = ...`, and the same of what an object of the trait
    /// calls through where one can be made: the records of the trait at its own parameters, in
    /// the trait's scope and as the program holds what they take, with a parameter for each
    /// projection they are written with.
    pub(crate) fn record_aliases(&self, trait_item: &Trait) -> Vec<Statement<'a>> {
        let (Some(names), Some(bound)) = (
            self.naming.records.get(&trait_item.symbol),
            own_bound(trait_item),
        ) else {
            return Vec::new();
        };
        let parameters = self.record_parameters(trait_item);
        let projected: Vec<String> = (0..parameters.len())
            .map(|index| Positional::Associated.name(index))
            .collect();
        let values_before = self.projections.replace(
            trait_item
                .generics
                .projections
                .iter()
                .map(|equality| (equality.projection.clone(), equality.value.clone()))
                .collect(),
        );
        let names_before = self.projection_names.replace(
            parameters
                .iter()
                .cloned()
                .zip(projected.iter().cloned())
                .collect(),
        );
        let applied_before = self.applied_names.replace(HashMap::new());
        let bounds_before = self.bounds.replace(trait_item.generics.bounds.clone());
        let records = self.as_program(|| {
            let record = self.expanded_dictionary_type(trait_item.symbol, &bound, false);
            let object = dyn_compatible(trait_item)
                .then(|| self.expanded_dictionary_type(trait_item.symbol, &bound, true));
            (record, object)
        });
        // Each parameter that stands for a type generic over types of its own is a `TypeLambda`,
        // which `associated_type_param` tells while the names are bound.
        // `Self` first, as `record_reference` gives it, then the trait's own type parameters.
        let type_params = || -> Vec<TypeParam<'a>> {
            let generics = &trait_item.generics.params;
            generics
                .iter()
                .filter(|param| param.id.is_self)
                .chain(generics.iter().filter(|param| {
                    !param.id.is_self && matches!(param.kind, GenericParamKind::Type)
                }))
                .map(|param| TypeParam {
                    name: self.generic_parameter(&param.id),
                    constraint: None,
                    default: None,
                })
                .chain(projected.iter().map(|name| TypeParam {
                    default: None,
                    ..self.associated_type_param(name)
                }))
                .collect()
        };
        let exported = self.naming.exports.contains(&trait_item.symbol);
        let (record, object) = records;
        let mut statements = vec![self.js.type_alias(
            names.get(RecordForm::Record),
            exported,
            type_params(),
            record,
        )];
        if let Some(object) = object {
            statements.push(self.js.type_alias(
                names.get(RecordForm::Object),
                exported,
                type_params(),
                object,
            ));
        }
        self.bounds.replace(bounds_before);
        self.applied_names.replace(applied_before);
        self.projection_names.replace(names_before);
        self.projections.replace(values_before);
        statements
    }

    /// The record type `form` of `trait_item` at `bound`: its alias at the bound's self type
    /// and arguments, and at each projection it is written with as `bound` gives it.
    pub(super) fn record_reference(
        &self,
        trait_item: &Trait,
        bound: &TraitRef,
        form: RecordForm,
    ) -> TSType<'a> {
        let Some(span) = self.symbol_span(trait_item.symbol) else {
            return self.js.ty_never();
        };
        let name = self.record_name(trait_item.symbol, form, span);
        let mut arguments = vec![self.compile_type(&bound.self_ty)];
        arguments.extend(
            trait_item
                .generics
                .params
                .iter()
                .filter(|param| !param.id.is_self)
                .zip(&bound.arguments)
                .filter_map(|(param, argument)| match (&param.kind, argument) {
                    (GenericParamKind::Type, GenericArgument::Type(ty)) => {
                        Some(self.compile_type(ty))
                    }
                    (GenericParamKind::Type, GenericArgument::Const(_))
                    | (GenericParamKind::Const(_), _) => None,
                }),
        );
        for projection in self.record_parameters(trait_item).iter() {
            let selected = substitute_trait_type(projection, trait_item, bound);
            arguments.push(self.projection_argument(&selected));
        }
        self.js.ty_ref(&name, arguments)
    }

    /// What a record type is given for `projection`: the type, or for one generic over types of
    /// its own the `TypeLambda` the scope names it by, and where none does any of its arguments,
    /// as a parameter of an item that cannot show the impl stands for.
    fn projection_argument(&self, projection: &Type) -> TSType<'a> {
        if !self.is_family(projection) {
            return self.compile_type(projection);
        }
        let named = self
            .projection_names
            .borrow()
            .get(&self.projection_key(projection))
            .cloned();
        named.map_or_else(
            || self.runtime_type(RuntimeType::TypeLambda),
            |name| self.js.ty_ref(&name, Vec::new()),
        )
    }
}
