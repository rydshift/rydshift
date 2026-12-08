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
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::TypeParam;
use super::super::super::names::Positional;
use super::super::super::naming::records::RecordForm;
use super::super::super::runtime::types::RuntimeType;
use super::super::super::types::held_as_runtime_hasher;
use super::super::projections::collect_projections;
use super::super::substitutions::substitute_trait_type;

/// The bound of `trait_item` at its own parameters, `Self` among them: what its record types are
/// written at.
pub(crate) fn own_bound(trait_item: &Trait) -> Option<TraitRef> {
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
    /// What `trait_item` declares equal to a type of its own projections: by its own equalities,
    /// those of the bounds of its associated types, as `type Sequence: SequenceWriter<Error =
    /// Self::Error>` fixes the sequence's error, and those of its supertraits.
    pub(crate) fn fixed_in_trait(&self, trait_item: &Trait) -> Vec<(Type, Type)> {
        own_bound(trait_item).map_or_else(
            || {
                trait_item
                    .generics
                    .projections
                    .iter()
                    .map(|equality| (equality.projection.clone(), equality.value.clone()))
                    .collect()
            },
            |bound| self.fixed_by_traits([&bound]),
        )
    }

    /// The projections of its own parameters a record of `trait_item` is written with, which its
    /// record types are generic over after those parameters, each as TypeScript tells it apart:
    /// what a record of a bound of the trait is written with (`record_projections`), and what its
    /// methods and constants name, but for what the trait itself declares equal to a type. The
    /// order is the projections' own, so every module and crate that names a record type gives
    /// its arguments in the order it is declared with.
    pub(crate) fn record_parameters(&self, trait_item: &Trait) -> Rc<Vec<Type>> {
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
        let declared: Vec<Type> = self
            .fixed_in_trait(trait_item)
            .iter()
            .map(|(projection, _)| self.projection_key(projection))
            .collect();
        // Kept as written, a const parameter among their arguments, which a bound substitutes;
        // two that TypeScript tells apart by nothing are one.
        let mut keyed: Vec<(Type, Type)> = found
            .iter()
            .filter(|projection| {
                !held_as_runtime_hasher(projection) && !self.nested_projection(projection)
            })
            .map(|projection| (self.projection_key(projection), projection.clone()))
            .filter(|(key, _)| {
                let mut mentioned = Vec::new();
                key.collect_parameters(&mut mentioned);
                !mentioned.is_empty()
                    && mentioned.iter().all(|parameter| own.contains(&parameter))
                    && !declared.contains(key)
            })
            .collect();
        keyed.sort_by_key(|(key, _)| format!("{key:?}"));
        keyed.dedup_by(|(later, _), (earlier, _)| later == earlier);
        let projections = Rc::new(
            keyed
                .into_iter()
                .map(|(_, projection)| projection)
                .collect(),
        );
        self.record_parameters
            .borrow_mut()
            .insert(trait_item.symbol, Rc::clone(&projections));
        projections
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
        let values_before = self
            .projections
            .replace(self.fixed_in_trait(trait_item).into_iter().collect());
        let names_before = self.projection_names.replace(
            parameters
                .iter()
                .map(|projection| self.projection_key(projection))
                .zip(projected.iter().cloned())
                .collect(),
        );
        let applied_before = self.applied_names.replace(HashMap::new());
        let bounds_before = self.bounds.replace(trait_item.generics.bounds.clone());
        let types_before = self.types.scope.take();
        // The nested pairs' types, a parameter of their own read member by member.
        let nested = self.bind_bound_types(std::slice::from_ref(&bound), 0);
        let nested_before = self.types.nested.replace(nested.clone());
        let records = self.as_program(|| {
            let record = self.expanded_dictionary_type(trait_item.symbol, &bound, false);
            let object = trait_item
                .dyn_compatible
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
                .chain(self.nested_type_params(&nested))
                .collect()
        };
        // Exported always: a module that bounds by the trait names its records, though it may
        // name nothing else of the trait's module.
        let (record, object) = records;
        let mut statements = self.types_interfaces(trait_item);
        statements.push(self.js.type_alias(
            names.get(RecordForm::Record),
            true,
            type_params(),
            record,
        ));
        if let Some(object) = object {
            statements.push(self.js.type_alias(
                names.get(RecordForm::Object),
                true,
                type_params(),
                object,
            ));
        }
        self.types.scope.replace(types_before);
        self.types.nested.replace(nested_before);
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
        // An alias written over parameters shows no type it stands for in that type's own form,
        // as a reference to a slice or an iterator's item: at a type, the record is written out.
        let written_out = !self
            .written_out_records
            .borrow()
            .contains(&trait_item.symbol);
        if written_out && !over_parameters(bound) {
            return self.written_record(trait_item, bound, form);
        }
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
            if written_out && !self.named_in_scope(&selected) {
                return self.written_record(trait_item, bound, form);
            }
            arguments.push(self.projection_argument(projection, &selected));
        }
        if !self.trait_types(trait_item).nested.is_empty() {
            arguments.push(self.nested_argument(bound, span));
        }
        self.js.ty_ref(&name, arguments)
    }

    /// The nested types of `bound`, of a trait with nested pairs, as the scope names them: what a
    /// record type of it is given after its projections.
    pub(crate) fn nested_argument(&self, bound: &TraitRef, span: SpanId) -> TSType<'a> {
        match self.types_object(bound) {
            Some(object) => self.nested_object_type(&object),
            None => {
                self.error(
                    span,
                    "rydshift: the associated types of a bound's associated types are not known where its record is named; this is a bug in rydshift",
                );
                self.js.ty_never()
            }
        }
    }

    /// Whether `projection`, a bound's projection, is a type the scope names by a parameter or
    /// reads from an object of types: no type the scope knows it to be, and no generic one it
    /// cannot name.
    fn named_in_scope(&self, projection: &Type) -> bool {
        if self.projections.contains(projection) {
            return false;
        }
        let key = self.projection_key(projection);
        self.projection_names.borrow().contains_key(&key)
            || self.applied_names.borrow().contains_key(projection)
            || self.projection_through_types(projection).is_some()
    }

    /// The record type `form` of `trait_item` written out at `bound`, as what the trait fixes
    /// gives its projections there.
    fn written_record(&self, trait_item: &Trait, bound: &TraitRef, form: RecordForm) -> TSType<'a> {
        let before = self.projections.snapshot();
        let fixed = self.fixed_by_traits([bound]);
        self.projections.extend(fixed);
        self.written_out_records
            .borrow_mut()
            .push(trait_item.symbol);
        let record =
            self.expanded_dictionary_type(trait_item.symbol, bound, form == RecordForm::Object);
        let _written = self.written_out_records.borrow_mut().pop();
        self.projections.replace(before);
        record
    }

    /// What a record type is given for its parameter `declared`, at a bound that makes it
    /// `projection`: the type, or where the parameter is generic over types of its own the
    /// `TypeLambda` the scope names it by, and where none does any of its arguments, as a
    /// parameter of an item that cannot show the impl stands for. A parameter that is one type
    /// gets one, applied where the scope's is generic.
    fn projection_argument(&self, declared: &Type, projection: &Type) -> TSType<'a> {
        if !self.is_family(declared) {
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

/// Whether `bound` names its self type and each type argument by a parameter or a projection.
fn over_parameters(bound: &TraitRef) -> bool {
    std::iter::once(&bound.self_ty)
        .chain(bound.types())
        .all(|ty| matches!(ty, Type::Parameter(_) | Type::Projection { .. }))
}
