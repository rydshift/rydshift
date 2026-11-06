//! TypeScript types for proof dictionaries passed to generic items.

mod iterator_types;
mod place_records;
mod std_records;

use oxc_ast::ast::{TSSignature, TSType};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

use super::super::TsCodegen;
use super::super::calls::records::members::runtime_bound;
use super::super::drops::carries_associated_glue;
use super::super::js::Param as JsParam;
use super::super::names::value_case;
use super::super::naming::associated_bound_member;
use super::super::runtime::dynamic::{AnyMember, DynDrop};
use super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::runtime::records::RecordParameter;
use super::super::runtime::{RuntimeType, RuntimeValue};
use super::substitutions::{
    mentions_self, renamed, renamed_apart, substitute_trait_ref, substitute_trait_type,
};

impl<'a> TsCodegen<'_, 'a> {
    /// The methods a trait object of `trait_id` calls through its vtable, with the associated
    /// types the object names. What else names `Self` is the concrete type, which only the
    /// vtable knows. A method generic of its own is bound `Self: Sized`, as Rust asks of a
    /// trait that has objects, and is no method of an object.
    pub(crate) fn user_dyn_dictionary_type(
        &self,
        trait_id: SymbolId,
        associated: &[(AssociatedTypeId, Type)],
    ) -> TSType<'a> {
        let Some(trait_item) = self.index.user_trait(TraitId::User(trait_id)) else {
            return self.js.ty_never();
        };
        let known = |ty: &Type| {
            ty.replaced(&|ty| match ty {
                Type::Projection {
                    trait_ref,
                    associated: id,
                } if mentions_self(&trait_ref.self_ty) => associated
                    .iter()
                    .find(|(named, _)| named == id)
                    .map(|(_, value)| value.clone()),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(_, _)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            })
        };
        let erased = |ty: &Type| {
            let ty = known(ty);
            if mentions_self(&ty) {
                self.js.ty_unknown()
            } else {
                self.compile_type(&ty)
            }
        };
        let methods = trait_item
            .methods
            .iter()
            .filter(|method| {
                !method
                    .generics
                    .params
                    .iter()
                    .any(|param| matches!(param.kind, GenericParamKind::Type))
            })
            .filter_map(|method| {
                let symbol = self.krate.symbols.get(method.symbol)?;
                let params = method
                    .params
                    .iter()
                    .enumerate()
                    .map(|(index, ty)| JsParam {
                        name: format!("arg{index}"),
                        ty: Some(erased(ty)),
                        optional: false,
                    })
                    .collect();
                Some(self.js.method_signature(
                    &value_case(&symbol.name),
                    Vec::new(),
                    params,
                    erased(&method.output),
                ))
            });
        self.js.ty_literal(methods.collect())
    }

    /// The type of a trait object's vtable. `None` for a standard trait whose objects are only
    /// handed to the runtime.
    pub(crate) fn dyn_vtable_type(&self, object: &TraitObject) -> Option<TSType<'a>> {
        match object.trait_id {
            TraitId::User(symbol) => Some(self.user_dyn_vtable_type(symbol, &object.associated)),
            TraitId::Std(StdTrait::Future) => Some(self.future_vtable_type(object)),
            // The identity of the value's type, which the vtable spreads and holds by name.
            TraitId::Std(StdTrait::Any) => {
                let identity = || {
                    self.js.ty_object(vec![(
                        AnyMember::TypeId.as_str().to_string(),
                        self.js.ty_string(),
                        true,
                    )])
                };
                Some(self.js.ty_intersection(vec![
                    identity(),
                    self.js.ty_object(vec![(
                        TraitRecordMember::Any.as_str().to_string(),
                        identity(),
                        true,
                    )]),
                    self.js.ty_literal(vec![self.dyn_drop_signature()]),
                ]))
            }
            // Its record, spread and by name, its formatting records and its glue.
            TraitId::Std(StdTrait::Error) => Some(self.runtime_type(RuntimeType::ErrorVtable)),
            // An object of auto traits alone is only dropped.
            TraitId::Std(marker) if marker.is_marker() => {
                Some(self.js.ty_literal(vec![self.dyn_drop_signature()]))
            }
            TraitId::Std(_) => None,
        }
    }

    /// The vtable of `dyn Future<Output = T>`: `poll` on the value it erases.
    fn future_vtable_type(&self, object: &TraitObject) -> TSType<'a> {
        let js = &self.js;
        let output = object
            .associated
            .iter()
            .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Output))
            .map_or(Type::Never, |(_, output)| output.clone());
        let context_ref = Type::Reference {
            mutable: true,
            pointee: Box::new(Type::Std(StdType::Context, Vec::new())),
        };
        let poll = || {
            js.method_signature(
                TraitMethod::Poll.as_str(),
                Vec::new(),
                vec![
                    JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(js.ty_unknown()),
                        optional: false,
                    },
                    JsParam {
                        name: RecordParameter::Right.as_str().to_string(),
                        ty: Some(self.compile_type(&context_ref)),
                        optional: false,
                    },
                ],
                self.compile_type(&Type::Std(StdType::Poll, vec![output.clone()])),
            )
        };
        let drop = js.optional_computed_method_signature(
            self.runtime_member(RuntimeValue::Dyn, DynDrop::Glue.as_str()),
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(js.ty_never()),
                optional: false,
            }],
            js.ty_void(),
        );
        js.ty_intersection(vec![
            js.ty_literal(vec![poll()]),
            js.ty_object(vec![(
                TraitRecordMember::Future.as_str().to_string(),
                js.ty_literal(vec![poll()]),
                true,
            )]),
            js.ty_literal(vec![drop]),
        ])
    }

    pub(crate) fn user_dyn_vtable_type(
        &self,
        trait_id: SymbolId,
        associated: &[(AssociatedTypeId, Type)],
    ) -> TSType<'a> {
        let Some(trait_item) = self.index.user_trait(TraitId::User(trait_id)) else {
            return self.js.ty_never();
        };
        let Some(span) = self.symbol_span(trait_id) else {
            return self.js.ty_never();
        };
        let own = self.krate.symbols.get(trait_id).map(|symbol| {
            (
                symbol.name.clone(),
                self.user_dyn_dictionary_type(trait_id, associated),
                true,
            )
        });
        let keyed = own
            .into_iter()
            .chain(trait_item.supertraits.iter().filter_map(|supertrait| {
                if !runtime_bound(supertrait.trait_id) {
                    return None;
                }
                let name = self.vtable_member(supertrait.trait_id, span)?;
                let record = match supertrait.trait_id {
                    TraitId::User(symbol) => self.user_dyn_dictionary_type(symbol, associated),
                    // The record of the concrete type, whose values the vtable alone knows.
                    TraitId::Std(_) => self.std_dictionary_type(&TraitRef {
                        trait_id: supertrait.trait_id,
                        self_ty: Type::Never,
                        arguments: Vec::new(),
                    }),
                };
                Some((name, record, true))
            }))
            .collect();
        self.js.ty_intersection(vec![
            self.user_dyn_dictionary_type(trait_id, associated),
            self.js.ty_object(keyed),
            self.js.ty_literal(vec![self.dyn_drop_signature()]),
        ])
    }

    /// The glue that drops the value, on a trait object that owns one with drop glue.
    fn dyn_drop_signature(&self) -> TSSignature<'a> {
        self.js.optional_computed_method_signature(
            self.runtime_member(RuntimeValue::Dyn, DynDrop::Glue.as_str()),
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.js.ty_never()),
                optional: false,
            }],
            self.js.ty_void(),
        )
    }

    /// The type of a record of `bound`. A record of a trait met again inside its own record
    /// type, as the bound of one of the trait's generic methods, is an `object` there: the
    /// record type is otherwise endless, and a method's parameters are checked both ways, so
    /// every record of the trait fits.
    pub(super) fn user_dictionary_type(&self, trait_id: SymbolId, bound: &TraitRef) -> TSType<'a> {
        if self.expanding_records.borrow().contains(&trait_id) {
            return self.js.ty_object_keyword();
        }
        self.expanding_records.borrow_mut().push(trait_id);
        let record = self.expanded_dictionary_type(trait_id, bound);
        let _expanded = self.expanding_records.borrow_mut().pop();
        record
    }

    fn expanded_dictionary_type(&self, trait_id: SymbolId, bound: &TraitRef) -> TSType<'a> {
        let Some(trait_item) = self.index.user_trait(TraitId::User(trait_id)) else {
            return self.js.ty_never();
        };
        // The parameters the bound names, which a method's own must not hide.
        let mut outer = Vec::new();
        bound.self_ty.collect_parameters(&mut outer);
        for argument in &bound.arguments {
            argument.collect_parameters(&mut outer);
        }
        let methods = trait_item.methods.iter().filter_map(|method| {
            let symbol = self.krate.symbols.get(method.symbol)?;
            let (generics, renaming) = renamed_apart(&method.generics, &outer);
            // Each parameter that stands for a callable is written as its signature.
            let callables = self.own_callables(Some(&trait_item.generics), &generics);
            let inlined = |ty: &Type| {
                ty.with_parameters(&|parameter| {
                    callables
                        .iter()
                        .find(|(id, _)| id == parameter)
                        .map(|(_, callable)| callable.clone())
                })
            };
            let mut params: Vec<JsParam<'a>> = method
                .params
                .iter()
                .map(|ty| inlined(&renamed(ty, &renaming)))
                .enumerate()
                .map(|(index, ty)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(
                        self.receiver_type(&ty, &substitute_trait_type(&ty, trait_item, bound)),
                    ),
                    optional: false,
                })
                .collect();
            // What the method takes for the generics it declares itself.
            let mut own = self.member_generics(
                &generics,
                &|own_bound| substitute_trait_ref(own_bound, trait_item, bound),
                trait_item.generics.bounds.len(),
                Self::glue_parameter_count(&trait_item.generics),
                &self.required_layouts(method.symbol),
                method.caller,
            );
            let selected_callables: Vec<_> = callables
                .iter()
                .map(|(parameter, callable)| {
                    (
                        parameter.clone(),
                        substitute_trait_type(callable, trait_item, bound),
                    )
                })
                .collect();
            self.inline_callables(&mut own, &selected_callables);
            let type_params = self.callable_type_params(
                &own.type_params,
                Some(&trait_item.generics),
                &generics,
                |ty| substitute_trait_type(ty, trait_item, bound),
            );
            params.extend(own.into_params());
            // A method signature checks its parameters both ways, so the record of an impl,
            // whose `&mut Self` is one representation, fits a parameter that allows either.
            Some(self.js.method_signature(
                &value_case(&symbol.name),
                type_params,
                params,
                self.compile_type(&substitute_trait_type(
                    &inlined(&renamed(&method.output, &renaming)),
                    trait_item,
                    bound,
                )),
            ))
        });
        let constants = trait_item
            .associated_constants
            .iter()
            .filter_map(|constant| {
                self.krate.symbols.get(constant.symbol).map(|symbol| {
                    // The function that gives the constant's value.
                    (
                        value_case(&symbol.name),
                        self.js.ty_function(
                            Vec::new(),
                            self.compile_type(&substitute_trait_type(
                                &constant.ty,
                                trait_item,
                                bound,
                            )),
                        ),
                        true,
                    )
                })
            });
        let supertraits = trait_item.supertraits.iter().filter_map(|supertrait| {
            let selected = substitute_trait_ref(supertrait, trait_item, bound);
            if !runtime_bound(selected.trait_id) {
                return None;
            }
            let span = self.krate.symbols.get(trait_item.symbol)?.span;
            let name = self.trait_record_member(selected.trait_id, span)?;
            let ty = match selected.trait_id {
                TraitId::User(symbol) => self.user_dictionary_type(symbol, &selected),
                TraitId::Std(_) => self.std_dictionary_type(&selected),
            };
            Some((name, ty, true))
        });
        let associated_bounds = trait_item.associated_types.iter().flat_map(|associated| {
            associated
                .bounds
                .iter()
                .enumerate()
                .filter_map(|(bound_index, associated_bound)| {
                    if !runtime_bound(associated_bound.trait_id) {
                        return None;
                    }
                    let selected = substitute_trait_ref(associated_bound, trait_item, bound);
                    let name = self.associated_bound_member_name(&associated.id, bound_index)?;
                    let ty = match selected.trait_id {
                        TraitId::User(symbol) => self.user_dictionary_type(symbol, &selected),
                        TraitId::Std(_) => self.std_dictionary_type(&selected),
                    };
                    Some((name, ty, true))
                })
        });
        // The glue of each associated type, where the impl's type for it has some.
        let associated_drops = trait_item
            .associated_types
            .iter()
            .filter_map(|associated| self.associated_drop_signature(bound, &associated.id));
        self.js.ty_literal(
            methods
                .chain(
                    constants
                        .chain(supertraits)
                        .chain(associated_bounds)
                        .map(|(key, ty, readonly)| self.js.property_signature(&key, ty, readonly)),
                )
                .chain(associated_drops)
                .collect(),
        )
    }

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
        let glue = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&projection)),
                optional: false,
            }],
            self.js.ty_void(),
        );
        Some(
            self.js
                .optional_property_signature(&self.associated_drop_member_name(associated)?, glue),
        )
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
