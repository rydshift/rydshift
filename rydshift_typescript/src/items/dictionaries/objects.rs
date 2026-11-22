//! The TypeScript types of a trait object of the crate's: its vtable and the methods it calls.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Type};

use super::super::super::TsCodegen;
use super::super::super::calls::records::members::runtime_bound;
use super::super::super::js::Param as JsParam;
use super::super::super::names::value_case;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::DynDrop;
use super::super::super::runtime::records::RecordParameter;
use super::super::substitutions::mentions_self;

/// The type argument a trait object of `trait_item` gives for `parameter`, one of the trait's
/// type parameters: `arguments` are the object's, after `Self`.
fn trait_argument(
    trait_item: &Trait,
    arguments: &[Type],
    parameter: &GenericParamId,
) -> Option<Type> {
    let position = trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        .position(|param| param.id == *parameter)?;
    arguments.get(position).cloned()
}

impl<'a> TsCodegen<'_, 'a> {
    /// Adds every runtime supertrait record of `trait_item`, including inherited ones, once.
    fn user_dyn_supertrait_types(
        &self,
        trait_item: &Trait,
        arguments: &[Type],
        associated: &[(AssociatedTypeId, Type)],
        span: SpanId,
        seen: &mut Vec<TraitId>,
        keyed: &mut Vec<(String, TSType<'a>, bool)>,
    ) {
        for supertrait in &trait_item.supertraits {
            // A supertrait whose methods take the value by value has no record in the vtable.
            let holds =
                matches!(supertrait.trait_id, TraitId::Std(held) if held.object_only_holds());
            if holds || !runtime_bound(supertrait.trait_id) || seen.contains(&supertrait.trait_id) {
                continue;
            }
            seen.push(supertrait.trait_id);
            let inherited: Vec<Type> = supertrait
                .arguments
                .iter()
                .map(|argument| {
                    argument.with_parameters(&|parameter| {
                        trait_argument(trait_item, arguments, parameter)
                    })
                })
                .collect();
            let record = match supertrait.trait_id {
                TraitId::User(symbol) => {
                    self.user_dyn_dictionary_type(symbol, &inherited, associated)
                }
                TraitId::Std(_) => {
                    let bound = TraitRef {
                        trait_id: supertrait.trait_id,
                        self_ty: Type::TraitObject(Box::new(TraitObject {
                            trait_id: TraitId::User(trait_item.symbol),
                            arguments: arguments.to_vec(),
                            associated: associated.to_vec(),
                        })),
                        arguments: inherited.clone(),
                    };
                    let before = self.projections.borrow().clone();
                    for projection in self.dictionary_projections(&bound) {
                        let Type::Projection {
                            associated: ref id, ..
                        } = projection
                        else {
                            continue;
                        };
                        if let Some((_, value)) = associated.iter().find(|(named, _)| named == id) {
                            self.projections
                                .borrow_mut()
                                .insert(projection, value.clone());
                        }
                    }
                    let outer = self.erase_dyn.replace(true);
                    let record = self.std_dictionary_type(&bound);
                    self.erase_dyn.set(outer);
                    *self.projections.borrow_mut() = before;
                    record
                }
            };
            if let Some(name) = self.vtable_member(supertrait.trait_id, span) {
                keyed.push((name, record, true));
            }
            if let TraitId::User(symbol) = supertrait.trait_id
                && let Some(declaration) = self.index.user_trait(TraitId::User(symbol))
            {
                self.user_dyn_supertrait_types(
                    declaration,
                    &inherited,
                    associated,
                    span,
                    seen,
                    keyed,
                );
            }
        }
    }

    /// The methods a trait object of `trait_id` calls through its vtable, with the associated
    /// types the object names. What else names `Self` is the concrete type, which only the
    /// vtable knows. A method generic of its own is bound `Self: Sized`, as Rust asks of a
    /// trait that has objects, and is no method of an object.
    pub(crate) fn user_dyn_dictionary_type(
        &self,
        trait_id: SymbolId,
        arguments: &[Type],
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
                Type::Parameter(parameter) => trait_argument(trait_item, arguments, parameter),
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
                | Type::Adt(..)
                | Type::Std(_, _)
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
                let mut params: Vec<JsParam<'a>> = method
                    .params
                    .iter()
                    .enumerate()
                    .map(|(index, ty)| JsParam {
                        name: format!("arg{index}"),
                        ty: Some(erased(ty)),
                        optional: false,
                    })
                    .collect();
                // What a method with bounds of its own is handed for them, as the record of the
                // impl the object was made of takes it, at the types the object fixes.
                let own = self
                    .member_generics(
                        &method.generics,
                        &|own_bound| TraitRef {
                            trait_id: own_bound.trait_id,
                            self_ty: known(&own_bound.self_ty),
                            arguments: own_bound.arguments.iter().map(known).collect(),
                        },
                        trait_item.generics.bounds.len(),
                        Self::glue_parameter_count(&trait_item.generics),
                        &self.required_layouts(method.symbol),
                        method.caller,
                    )
                    .with_codecs(
                        self.required_codecs(method.symbol, &|ty| known(ty)),
                        &self.js,
                    );
                params.extend(own.into_params());
                Some(self.js.method_signature(
                    &value_case(&symbol.name),
                    Vec::new(),
                    params,
                    erased(&method.output),
                ))
            });
        self.js.ty_literal(methods.collect())
    }
    pub(crate) fn user_dyn_vtable_type(
        &self,
        trait_id: SymbolId,
        arguments: &[Type],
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
                self.user_dyn_dictionary_type(trait_id, arguments, associated),
                true,
            )
        });
        let mut keyed: Vec<_> = own.into_iter().collect();
        let mut seen = vec![TraitId::User(trait_id)];
        self.user_dyn_supertrait_types(
            trait_item, arguments, associated, span, &mut seen, &mut keyed,
        );
        self.js.ty_intersection(vec![
            self.user_dyn_dictionary_type(trait_id, arguments, associated),
            self.js.ty_object(keyed),
            self.dyn_runtime_members(),
        ])
    }

    /// What the runtime keeps on a vtable beside the trait's members: the glue that drops the
    /// value, on a trait object that owns one with drop glue, and the key its object crosses a
    /// worker's message by.
    pub(super) fn dyn_runtime_members(&self) -> TSType<'a> {
        self.js.ty_literal(vec![
            self.js.optional_computed_method_signature(
                self.runtime_member(RuntimeValue::Dyn, DynDrop::Glue.as_str()),
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.js.ty_unknown()),
                    optional: false,
                }],
                self.js.ty_void(),
            ),
            self.js.optional_computed_property_signature(
                self.runtime_member(RuntimeValue::Dyn, DynDrop::CopyKey.as_str()),
                self.js.ty_string(),
            ),
        ])
    }
}
