//! Generic associated types as TypeScript names them. TypeScript has no type parameter that takes
//! arguments of its own, so one that stands for an associated type generic over types of its own
//! is a `TypeLambda`, written at the arguments a projection gives as `Applied<Lambda, [...]>`. The
//! value an impl gives the type is an interface whose `target` reads them from
//! `this["arguments"]`, which a caller that knows the impl hands for the parameter.

use std::collections::HashMap;

use oxc_ast::ast::{Statement, TSType};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::{GenericArgument, GenericParamKind, TraitRef};
use rydshift_ir::item::{AssociatedTypeValue, Impl};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::super::calls::instantiate::instantiate_type;
use super::super::js::TypeParam;
use super::super::names::Positional;
use super::super::runtime::types::RuntimeType;
use super::projections::collect_projections;

/// The member of a `TypeLambda` its arguments are read from, and the one that gives the type.
const ARGUMENTS: &str = "arguments";
const TARGET: &str = "target";

impl<'a> TsCodegen<'_, 'a> {
    /// How many arguments of `projection` are its trait's, and the kind of each parameter of the
    /// associated type's own, where it is a type of a trait of the crate's generic over types of
    /// its own.
    fn family_parameters(&self, projection: &Type) -> Option<(usize, Vec<GenericParamKind>)> {
        let Type::Projection {
            trait_ref,
            associated,
        } = projection
        else {
            return None;
        };
        let trait_item = self.index.user_trait(trait_ref.trait_id)?;
        let declaration = trait_item
            .associated_types
            .iter()
            .find(|declared| declared.id == *associated)?;
        let kinds: Vec<GenericParamKind> = declaration
            .own_params
            .iter()
            .map(|param| param.kind.clone())
            .collect();
        kinds
            .iter()
            .any(|kind| matches!(kind, GenericParamKind::Type))
            .then(|| {
                let trait_arguments = trait_item
                    .generics
                    .params
                    .iter()
                    .filter(|param| !param.id.is_self)
                    .count();
                (trait_arguments, kinds)
            })
    }

    /// Whether `projection` projects a type generic over types of its own, or a type of one,
    /// which a parameter stands for as a `TypeLambda` of the arguments that type is given.
    pub(crate) fn is_family(&self, projection: &Type) -> bool {
        self.family_parameters(projection).is_some() || self.nested_family(projection).is_some()
    }

    /// The projection of a type generic over types of its own that `projection` projects a type
    /// of, the self type or an argument of its bound.
    pub(crate) fn nested_family(&self, projection: &Type) -> Option<Type> {
        let Type::Projection { trait_ref, .. } = projection else {
            return None;
        };
        let mut named = Vec::new();
        collect_projections(&trait_ref.self_ty, &mut named);
        for argument in trait_ref.types() {
            collect_projections(argument, &mut named);
        }
        named
            .into_iter()
            .find(|held| self.family_parameters(held).is_some())
    }

    /// The types `projection` gives the type parameters its type is generic over: its own, or
    /// those of the type it projects a type of.
    fn family_arguments(&self, projection: &Type) -> Vec<Type> {
        if self.family_parameters(projection).is_none()
            && let Some(inner) = self.nested_family(projection)
        {
            return self.own_arguments(&inner);
        }
        self.own_arguments(projection)
    }

    /// The types `projection` gives the type parameters of the associated type's own.
    fn own_arguments(&self, projection: &Type) -> Vec<Type> {
        let (Some((trait_arguments, kinds)), Type::Projection { trait_ref, .. }) =
            (self.family_parameters(projection), projection)
        else {
            return Vec::new();
        };
        trait_ref
            .arguments
            .iter()
            .skip(trait_arguments)
            .zip(&kinds)
            .filter_map(|(argument, kind)| match (argument, kind) {
                (GenericArgument::Type(ty), GenericParamKind::Type) => Some(ty.clone()),
                (GenericArgument::Type(_) | GenericArgument::Const(_), _) => None,
            })
            .collect()
    }

    /// The type parameter `name` declares, of the associated types the item it is of names: a
    /// `TypeLambda` where it stands for a type generic over types of its own.
    pub(crate) fn associated_type_param(&self, name: &str) -> TypeParam<'a> {
        let applied = self
            .applied_names
            .borrow()
            .values()
            .any(|named| named == name);
        let family = !applied
            && self
                .projection_names
                .borrow()
                .iter()
                .any(|(projection, named)| named == name && self.is_family(projection));
        // Where a call cannot show the impl, as where what the type gives names another type
        // generic over types of its own, the parameter stands for any type of its arguments. The
        // others default to what inference gives one it has no candidate for, as an item declares
        // its associated types last and no parameter without a default follows one with one.
        let applied = self.declared_associated(name);
        TypeParam {
            name: name.to_owned(),
            constraint: family.then(|| self.runtime_type(RuntimeType::TypeLambda)),
            default: if family {
                Some(self.runtime_type(RuntimeType::TypeLambda))
            } else if applied {
                Some(self.js.ty_unknown())
            } else {
                None
            },
        }
    }

    /// Whether `name` is a parameter the item being written declares for an associated type.
    fn declared_associated(&self, name: &str) -> bool {
        self.projection_names
            .borrow()
            .values()
            .chain(self.applied_names.borrow().values())
            .any(|named| named == name)
    }

    /// `projection`, which the parameter `name` stands for: the parameter, or what it gives at the
    /// arguments `projection` gives the type's own parameters.
    pub(crate) fn named_projection(&self, name: &str, projection: &Type) -> TSType<'a> {
        let arguments = self.family_arguments(projection);
        if arguments.is_empty() {
            return self.js.ty_ref(name, Vec::new());
        }
        let arguments = arguments
            .iter()
            .map(|argument| self.compile_type(argument))
            .collect();
        self.runtime_type_with_arguments(
            RuntimeType::Applied,
            vec![
                self.js.ty_ref(name, Vec::new()),
                self.js.ty_tuple(arguments),
            ],
        )
    }

    /// Records the value each of `values`, an impl's of `trait_ref`, gives a type generic over types
    /// of its own, each written as `written` writes it.
    pub(crate) fn record_family_values(
        &self,
        trait_ref: &TraitRef,
        values: &[AssociatedTypeValue],
        written: &dyn Fn(&Type) -> Type,
    ) {
        for value in values {
            let projection = Type::Projection {
                trait_ref: Box::new(trait_ref.clone()),
                associated: value.id.clone(),
            };
            if !self.is_family(&projection) {
                continue;
            }
            let own = value
                .own_params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| param.id.clone())
                .collect();
            self.family_values
                .borrow_mut()
                .insert(self.projection_key(&projection), (own, written(&value.ty)));
        }
    }

    /// What `projection` is where an impl in scope gives its type a value: that value at the
    /// arguments `projection` gives the type's own parameters.
    pub(crate) fn family_value(&self, projection: &Type) -> Option<Type> {
        let (own, value) = self
            .family_values
            .borrow()
            .get(&self.projection_key(projection))
            .cloned()?;
        let arguments = self.family_arguments(projection);
        Some(value.with_parameters(&|parameter| {
            own.iter()
                .position(|candidate| candidate == parameter)
                .and_then(|position| arguments.get(position))
                .cloned()
        }))
    }

    /// The type a parameter of the value's own reads from the interface it is of, where one is
    /// being written: `this["arguments"][position]`.
    pub(crate) fn lambda_argument(
        &self,
        parameter: &rydshift_ir::generics::GenericParamId,
    ) -> Option<TSType<'a>> {
        let position = *self.lambda_arguments.borrow().get(parameter)?;
        Some(
            self.js.ty_indexed(
                self.js
                    .ty_indexed(self.js.ty_this(), self.js.ty_string_literal(ARGUMENTS)),
                self.js.ty_index_literal(position),
            ),
        )
    }

    /// The name `associated` is declared by, as the name of an interface of a type of a value
    /// names it.
    pub(crate) fn associated_label(&self, associated: &AssociatedTypeId) -> Option<String> {
        match associated {
            AssociatedTypeId::User(symbol) => Some(self.krate.symbols.get(*symbol)?.name.clone()),
            AssociatedTypeId::Std(made) => Some(made.as_str().to_owned()),
        }
    }

    /// The projection of a type generic over types of its own that `projection` projects a type
    /// of, by way of the projected type of each step, with the name of each type on the way out
    /// from it.
    pub(crate) fn family_path(&self, projection: &Type) -> Option<(Type, Vec<String>)> {
        let mut path = Vec::new();
        let mut current = projection;
        loop {
            if self.family_parameters(current).is_some() {
                path.reverse();
                return Some((current.clone(), path));
            }
            let Type::Projection {
                trait_ref,
                associated,
            } = current
            else {
                return None;
            };
            path.push(self.associated_label(associated)?);
            current = &trait_ref.self_ty;
        }
    }

    /// The name of the interface of the value `implementation` gives `associated`.
    fn lambda_name(&self, implementation: &Impl, associated: &AssociatedTypeId) -> Option<String> {
        let binding = &self.naming.symbols.get(&implementation.symbol)?.binding;
        let AssociatedTypeId::User(symbol) = associated else {
            return None;
        };
        let name = &self.krate.symbols.get(*symbol)?.name;
        Some(format!("{binding}_{name}"))
    }

    /// The projections of the impl's parameters `value` names, each a parameter of its interface
    /// after the impl's own, as TypeScript tells them apart.
    fn lambda_projections(&self, value: &AssociatedTypeValue) -> Vec<Type> {
        let mut projections = Vec::new();
        collect_projections(&value.ty, &mut projections);
        let mut keys: Vec<Type> = projections
            .iter()
            .filter(|projection| !self.projections.borrow().contains_key(*projection))
            .map(|projection| self.projection_key(projection))
            .collect();
        keys.sort_by_key(|projection| format!("{projection:?}"));
        keys.dedup();
        keys
    }

    /// The interface of the value `implementation` gives each type of its trait generic over types
    /// of its own, generic over the impl's type parameters and the projections of them it names.
    pub(crate) fn family_lambdas(&self, implementation: &Impl) -> Vec<Statement<'a>> {
        let Some(trait_ref) = implementation.trait_ref.as_ref() else {
            return Vec::new();
        };
        implementation
            .associated_types
            .iter()
            .filter(|value| {
                self.family_parameters(&Type::Projection {
                    trait_ref: Box::new(trait_ref.clone()),
                    associated: value.id.clone(),
                })
                .is_some()
            })
            .flat_map(|value| self.value_lambdas(implementation, value))
            .collect()
    }

    /// The interface of `value`, the value `implementation` gives a type generic over types of its
    /// own, and of each type of it the impls of the type's bounds give, after its name and the
    /// name of that type.
    fn value_lambdas(
        &self,
        implementation: &Impl,
        value: &AssociatedTypeValue,
    ) -> Vec<Statement<'a>> {
        let Some(name) = self.lambda_name(implementation, &value.id) else {
            return Vec::new();
        };
        let arguments: HashMap<_, _> = value
            .own_params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .enumerate()
            .map(|(position, param)| (param.id.clone(), position))
            .collect();
        let projected = self.lambda_projections(value);
        let names: Vec<String> = (0..projected.len())
            .map(|index| Positional::Associated.name(index))
            .collect();
        let outer_arguments = self.lambda_arguments.replace(arguments);
        let outer_names = self.projection_names.replace(
            projected
                .iter()
                .cloned()
                .zip(names.iter().cloned())
                .collect(),
        );
        // What the value is, then what each impl of a bound of the type gives each type of its
        // trait at the value, and what `into_iter` makes of each of those, each after the name of
        // each type on the way.
        let mut held: Vec<(Vec<String>, Type)> = vec![(Vec::new(), value.ty.clone())];
        for proof in &value.proofs {
            let ProofSource::Local(symbol) = proof.source else {
                continue;
            };
            let Some(bound_impl) = self.index.implementation_of(symbol) else {
                continue;
            };
            for bound_value in &bound_impl.associated_types {
                let Some(label) = self.associated_label(&bound_value.id) else {
                    continue;
                };
                let ty =
                    instantiate_type(&bound_value.ty, &bound_impl.generics, &proof.type_arguments);
                held.push((vec![label], ty));
            }
        }
        let reached: Vec<(Vec<String>, Type)> = held
            .iter()
            .filter_map(|(path, ty)| Some((path.clone(), ty.made_into_iterator()?)))
            .flat_map(|(path, (item, iterator))| {
                [
                    (StdAssociatedType::Item, item),
                    (StdAssociatedType::IntoIter, iterator),
                ]
                .into_iter()
                .map(move |(made, ty)| {
                    let mut path = path.clone();
                    path.push(made.as_str().to_owned());
                    (path, ty)
                })
            })
            .collect();
        for (path, ty) in reached {
            if !held.iter().any(|(named, _)| *named == path) {
                held.push((path, ty));
            }
        }
        let targets: Vec<(String, TSType<'a>)> = held
            .iter()
            .map(|(path, ty)| {
                let named = std::iter::once(name.clone())
                    .chain(path.iter().cloned())
                    .collect::<Vec<_>>()
                    .join("_");
                (named, self.compile_type(ty))
            })
            .collect();
        let type_params = || -> Vec<TypeParam<'a>> {
            implementation
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| TypeParam {
                    name: self.generic_parameter(&param.id),
                    constraint: None,
                    default: None,
                })
                .chain(names.iter().map(|named| self.associated_type_param(named)))
                .collect()
        };
        let statements = targets
            .into_iter()
            .map(|(named, target)| {
                self.js.interface_decl(
                    &named,
                    self.naming.exports.contains(&implementation.symbol),
                    type_params(),
                    &self.runtime_type_name(RuntimeType::TypeLambda),
                    vec![self.js.property_signature(TARGET, target, true)],
                )
            })
            .collect();
        self.projection_names.replace(outer_names);
        self.lambda_arguments.replace(outer_arguments);
        statements
    }

    /// What `projection` is where `proof`, of its bound, is of an impl of the crate's: the value the
    /// impl gives its type, at the proof's types and the arguments `projection` gives the type's
    /// own parameters.
    pub(crate) fn proved_value(&self, proof: &Proof, projection: &Type) -> Option<Type> {
        let ProofSource::Local(symbol) = proof.source else {
            return None;
        };
        let Type::Projection { associated, .. } = projection else {
            return None;
        };
        let implementation = self.index.implementation_of(symbol)?;
        let value = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)?;
        let own: Vec<_> = value
            .own_params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| param.id.clone())
            .collect();
        let arguments = self.own_arguments(projection);
        // A type generic over types of its own named with no arguments stands for itself.
        if !own.is_empty() && arguments.is_empty() {
            return None;
        }
        let instantiated =
            instantiate_type(&value.ty, &implementation.generics, &proof.type_arguments);
        Some(instantiated.with_parameters(&|parameter| {
            own.iter()
                .position(|candidate| candidate == parameter)
                .and_then(|position| arguments.get(position))
                .cloned()
        }))
    }

    /// The interface of the value the impl `proof` proves gives `associated`, at the proof's
    /// types, where the proof is of an impl of the crate's.
    pub(crate) fn proved_lambda(
        &self,
        proof: &Proof,
        associated: &AssociatedTypeId,
        path: &[String],
    ) -> Option<TSType<'a>> {
        let ProofSource::Local(symbol) = proof.source else {
            return None;
        };
        let implementation = self.index.implementation_of(symbol)?;
        let value = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)?;
        let name = self.lambda_name(implementation, associated)?;
        // A type of the value, which an impl of a bound of the type gives, or of that in turn,
        // after its name and the name of each type on the way.
        let name = std::iter::once(name)
            .chain(path.iter().cloned())
            .collect::<Vec<_>>()
            .join("_");
        let arguments = proof
            .type_arguments
            .iter()
            .cloned()
            .chain(self.lambda_projections(value).iter().map(|projection| {
                instantiate_type(projection, &implementation.generics, &proof.type_arguments)
            }))
            .map(|ty| self.compile_type(&ty))
            .collect();
        Some(self.js.ty_ref(&name, arguments))
    }
}
