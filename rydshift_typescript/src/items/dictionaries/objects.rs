//! The TypeScript types of a trait object of the crate's: its vtable and the methods it calls.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericArgument, GenericParamId, GenericParamKind, Generics, ProjectionEquality, TraitRef,
};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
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

/// The argument a trait object of `trait_item` gives for `parameter`, one of the trait's
/// parameters: `arguments` are the object's, after `Self`.
fn trait_argument(
    trait_item: &Trait,
    arguments: &[GenericArgument],
    parameter: &GenericParamId,
) -> Option<GenericArgument> {
    let position = trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .position(|param| param.id == *parameter)?;
    arguments.get(position).cloned()
}

impl<'a> TsCodegen<'_, 'a> {
    /// Adds every runtime supertrait record of `trait_item`, including inherited ones, once.
    fn user_dyn_supertrait_types(
        &self,
        trait_item: &Trait,
        arguments: &[GenericArgument],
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
            let inherited = supertrait
                .with_arguments(&|parameter| trait_argument(trait_item, arguments, parameter))
                .arguments;
            let inherited_types: Vec<Type> = inherited
                .iter()
                .filter_map(GenericArgument::as_type)
                .cloned()
                .collect();
            let record = match supertrait.trait_id {
                TraitId::User(symbol) => {
                    self.user_dyn_dictionary_type(symbol, &inherited, associated)
                }
                TraitId::Std(_) => self.std_dyn_supertrait_type(
                    trait_item,
                    arguments,
                    associated,
                    supertrait.trait_id,
                    &inherited_types,
                ),
            };
            // What a supertrait of the standard library's stands on, the object's vtable holds
            // beside it, as an impl's record does.
            if let TraitId::Std(held) = supertrait.trait_id {
                for (implied, implied_arguments) in std_supertraits(held, &inherited_types) {
                    let implied = TraitId::Std(implied);
                    if seen.contains(&implied) {
                        continue;
                    }
                    seen.push(implied);
                    let record = self.std_dyn_supertrait_type(
                        trait_item,
                        arguments,
                        associated,
                        implied,
                        &implied_arguments,
                    );
                    if let Some(name) = self.vtable_member(implied, span) {
                        keyed.push((name, record, true));
                    }
                }
            }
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
        arguments: &[GenericArgument],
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
                Type::Parameter(parameter) => trait_argument(trait_item, arguments, parameter)
                    .and_then(|argument| argument.as_type().cloned()),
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
                // What the method's own bounds fix associated types at, at the types the object
                // fixes, and a type parameter of the method's own for each other they name.
                let (before, associated) = self.bind_own_projections(
                    &Generics {
                        params: method.generics.params.clone(),
                        bounds: method
                            .generics
                            .bounds
                            .iter()
                            .map(|bound| bound.map_types(known))
                            .collect(),
                        projections: method
                            .generics
                            .projections
                            .iter()
                            .map(|equality| ProjectionEquality {
                                projection: known(&equality.projection),
                                value: known(&equality.value),
                            })
                            .collect(),
                    },
                    method
                        .params
                        .iter()
                        .chain(std::iter::once(&method.output))
                        .map(&known)
                        .collect::<Vec<_>>()
                        .iter(),
                );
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
                params.extend(self.object_method_generic_params(trait_item, method, &known));
                let signature = self.js.method_signature(
                    &value_case(&symbol.name),
                    associated
                        .iter()
                        .map(|name| self.associated_type_param(name))
                        .collect(),
                    params,
                    erased(&method.output),
                );
                self.restore_projections(before);
                Some(signature)
            });
        self.js.ty_literal(methods.collect())
    }
    pub(crate) fn user_dyn_vtable_type(
        &self,
        trait_id: SymbolId,
        arguments: &[GenericArgument],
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
    /// value, on a trait object that owns one with drop glue, the key its object crosses a
    /// worker's message by, and the mark of a value a `&mut` reaches through a `Ref`.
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
            self.js.optional_computed_property_signature(
                self.runtime_member(RuntimeValue::Dyn, DynDrop::Placed.as_str()),
                self.js.ty_boolean(),
            ),
        ])
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record type the vtable of an object of `trait_item`, at `arguments` and fixing
    /// `associated`, holds of its supertrait `trait_id` of the standard library's at `inherited`.
    fn std_dyn_supertrait_type(
        &self,
        trait_item: &Trait,
        arguments: &[GenericArgument],
        associated: &[(AssociatedTypeId, Type)],
        trait_id: TraitId,
        inherited: &[Type],
    ) -> TSType<'a> {
        let bound = TraitRef::of_types(
            trait_id,
            Type::TraitObject(Box::new(TraitObject {
                trait_id: TraitId::User(trait_item.symbol),
                arguments: arguments.to_vec(),
                associated: associated.to_vec(),
            })),
            inherited.to_vec(),
        );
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
        // The object itself, which its vtable's records take, is erased; every other type,
        // another trait's object among them, is written as it is.
        self.erased_objects.borrow_mut().push(bound.self_ty.clone());
        let record = self.std_dictionary_type(&bound);
        let _erased = self.erased_objects.borrow_mut().pop();
        *self.projections.borrow_mut() = before;
        record
    }
}

/// What the standard library's trait `held`, at `arguments`, stands on that has a record: the
/// supertraits whose records its impl's record holds beside its own.
fn std_supertraits(held: StdTrait, arguments: &[Type]) -> Vec<(StdTrait, Vec<Type>)> {
    if held == StdTrait::DoubleEndedIterator || held == StdTrait::ExactSizeIterator {
        vec![(StdTrait::Iterator, Vec::new())]
    } else if held == StdTrait::View(ViewTrait::BorrowMut) {
        vec![(StdTrait::View(ViewTrait::Borrow), arguments.to_vec())]
    } else if held == StdTrait::DerefMut {
        vec![(StdTrait::Deref, Vec::new())]
    } else if held == StdTrait::IndexMut {
        vec![(StdTrait::Index, arguments.to_vec())]
    } else if held == StdTrait::BufRead {
        vec![(StdTrait::IoRead, Vec::new())]
    } else if held == StdTrait::PartialOrd {
        vec![(StdTrait::PartialEq, arguments.to_vec())]
    } else if held == StdTrait::Error {
        vec![
            (StdTrait::Fmt(FmtTrait::Debug), Vec::new()),
            (StdTrait::Fmt(FmtTrait::Display), Vec::new()),
        ]
    } else {
        Vec::new()
    }
}
