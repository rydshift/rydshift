//! The types the crate's own code instances the type parameters of its free functions, of the
//! free functions of the crates it links, its trait impls and its traits at. Generic code that
//! reads the address of a pointer to a parameter's type reads it at each of those types, where the
//! crate alone reaches the function or the impl and names them wherever it does; any other
//! parameter may stand for any type.

mod projected;
mod selected;

pub(super) use projected::Targets;
use selected::LinkedOwners;

use std::collections::{HashMap, HashSet};

use crate::Crate;
use crate::body::Body;
use crate::call::CallItem;
use crate::expression::ExpressionKind;
use crate::generics::{GenericParamId, GenericParamKind, Generics};
use crate::item::{Code, Item};
use crate::symbol::SymbolId;
use crate::types::Type;
use crate::walk_ref::visit_expression;

/// How many types one read may stand for before it is kept as it is: a function that calls itself
/// at a type made of its parameter has no end of them.
pub(super) const MOST_INSTANCES: usize = 256;

/// The types each type parameter of a free function or a trait impl of the crate is instanced at.
#[derive(Clone, Default)]
pub struct ParameterInstances {
    /// Those of the functions only the crate calls, and only where it names their arguments.
    known: HashMap<GenericParamId, Vec<Type>>,
    /// What the projections instances make of known types are.
    targets: Targets,
}

impl ParameterInstances {
    /// The instances `krate`'s bodies name of the type parameters of its free functions, and its
    /// proofs of those of its trait impls; and of those of the items of the crates it links whose
    /// places they read, which this crate's references reach only through its own calls and
    /// proofs.
    pub fn of(krate: &Crate) -> Result<Self, String> {
        let items = || krate.modules.iter().flat_map(|module| module.items.iter());
        let mut parameters: HashMap<SymbolId, Vec<GenericParamId>> = HashMap::new();
        for item in items() {
            match item {
                Item::Function(function)
                    if !function.reachable && matches!(function.code, Code::Body { .. }) =>
                {
                    let types = type_parameters(&function.generics);
                    if !types.is_empty() {
                        parameters.insert(function.symbol, types);
                    }
                }
                // A call of an inherent method hands the impl's type arguments, then its own.
                Item::Impl(implementation) if implementation.trait_ref.is_none() => {
                    let own = type_parameters(&implementation.generics);
                    for function in &implementation.functions {
                        if function.reachable || !matches!(function.code, Code::Body { .. }) {
                            continue;
                        }
                        let types: Vec<GenericParamId> = own
                            .iter()
                            .cloned()
                            .chain(type_parameters(&function.generics))
                            .collect();
                        if !types.is_empty() {
                            parameters.insert(function.symbol, types);
                        }
                    }
                }
                _ => {}
            }
        }
        let mut calls: Vec<(SymbolId, &[Type])> = Vec::new();
        let mut named = HashSet::new();
        for body in items().flat_map(bodies) {
            visit_expression(&body.value, &mut |expression| match &expression.kind {
                ExpressionKind::Call { call, .. } | ExpressionKind::Function(call) => {
                    if let CallItem::Function(symbol) = &call.item {
                        calls.push((*symbol, &call.type_arguments));
                    }
                }
                // A function named bare is handed on as it is, at arguments not written here.
                ExpressionKind::Item(symbol) => {
                    named.insert(*symbol);
                }
                _ => {}
            });
        }
        let linked = LinkedOwners::of(krate)?;
        parameters.extend(linked.functions.clone());
        let mut known = called_instances(parameters, &calls, &named);
        known.extend(selected::impl_instances(krate, &linked));
        known.extend(selected::trait_instances(krate));
        Ok(ParameterInstances {
            known,
            targets: Targets::of(krate),
        })
    }

    /// The types `read` stands for: itself at each instance of the parameters it names, where
    /// each is known; else itself, which may be any type.
    pub fn instanced(&self, read: &Type) -> Vec<Type> {
        let mut done: Vec<Type> = Vec::new();
        let mut pending = vec![read.clone()];
        while let Some(ty) = pending.pop() {
            let mut params = Vec::new();
            ty.collect_parameters(&mut params);
            let Some(param) = params.first() else {
                let ty = self.targets.resolved(&ty);
                if !done.contains(&ty) {
                    done.push(ty);
                }
                continue;
            };
            let Some(instances) = self.known.get(param) else {
                return vec![read.clone()];
            };
            for instance in instances {
                pending.push(ty.with_parameters(&|id| (id == param).then(|| instance.clone())));
            }
            if pending.len().saturating_add(done.len()) > MOST_INSTANCES {
                return vec![read.clone()];
            }
        }
        done
    }
}

/// The type parameters `generics` declares, in order.
pub(super) fn type_parameters(generics: &Generics) -> Vec<GenericParamId> {
    generics
        .params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
        .map(|param| param.id.clone())
        .collect()
}

/// The instances `calls` hand each of `parameters`, by function: those of a function the calls
/// hand other than one type argument for each of its type parameters, or that is `named` bare,
/// are not known.
fn called_instances(
    parameters: HashMap<SymbolId, Vec<GenericParamId>>,
    calls: &[(SymbolId, &[Type])],
    named: &HashSet<SymbolId>,
) -> HashMap<GenericParamId, Vec<Type>> {
    let mut found: HashMap<GenericParamId, Vec<Type>> = HashMap::new();
    let mut unknown: HashSet<SymbolId> = named.clone();
    for (symbol, arguments) in calls {
        let Some(params) = parameters.get(symbol) else {
            continue;
        };
        if params.len() != arguments.len() {
            unknown.insert(*symbol);
            continue;
        }
        for (param, argument) in params.iter().zip(arguments.iter()) {
            // A call at the parameter itself, as a recursive one, instances it at nothing new.
            if *argument == Type::Parameter(param.clone()) {
                continue;
            }
            let instances = found.entry(param.clone()).or_default();
            if !instances.contains(argument) {
                instances.push(argument.clone());
            }
        }
    }
    // A parameter that functions share, as an impl's is its methods', is known only where the
    // calls of every one of them are.
    let unknown_params: HashSet<GenericParamId> = parameters
        .iter()
        .filter(|(symbol, _)| unknown.contains(symbol))
        .flat_map(|(_, params)| params.iter().cloned())
        .collect();
    parameters
        .into_values()
        .flatten()
        .filter(|param| !unknown_params.contains(param))
        .map(|param| {
            let instances = found.remove(&param).unwrap_or_default();
            (param, instances)
        })
        .collect()
}

/// The bodies of `item`: its functions', and a constant's.
fn bodies(item: &Item) -> Vec<&Body> {
    let mut found: Vec<&Body> = item
        .functions()
        .into_iter()
        .filter_map(|function| match &function.code {
            Code::Body { body, .. } => Some(body.as_ref()),
            Code::Island(_) | Code::Declared { .. } => None,
        })
        .collect();
    if let Item::Constant(constant) = item {
        found.push(&constant.body);
    }
    found
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use std::collections::HashSet;

    use super::super::{Addressed, Addresses};
    use super::{ParameterInstances, Targets, called_instances};
    use crate::generics::{GenericParamId, ParamOwner};
    use crate::std_item::StdType;
    use crate::symbol::{CrateKey, SpanId, SymbolId};
    use crate::types::{IntType, Ty, Type, Tys};

    fn parameter(index: u32) -> GenericParamId {
        GenericParamId {
            index,
            name: format!("P{index}"),
            is_self: false,
            owner: ParamOwner::Item(SymbolId {
                krate: CrateKey(1),
                index: 7,
            }),
        }
    }

    fn slice_of(element: Type) -> Type {
        Type::Slice(Ty::new(element))
    }

    fn text() -> Type {
        Type::Std(StdType::String, Tys::new(Vec::new()))
    }

    fn vector_of(element: Type) -> Type {
        Type::Std(StdType::Vec, Tys::new(vec![element]))
    }

    fn linked_function() -> SymbolId {
        SymbolId {
            krate: CrateKey(2),
            index: 9,
        }
    }

    fn linked_parameter() -> GenericParamId {
        GenericParamId {
            index: 0,
            name: "P".to_owned(),
            is_self: false,
            owner: ParamOwner::Item(linked_function()),
        }
    }

    #[test]
    fn a_linked_function_is_instanced_at_what_the_crate_calls_it_with() {
        let parameters = HashMap::from([(linked_function(), vec![linked_parameter()])]);
        let at_byte = [Type::Int(IntType::U8)];
        let at_text = [text()];
        let calls = [
            (linked_function(), &at_byte[..]),
            (linked_function(), &at_text[..]),
        ];
        let known = called_instances(parameters, &calls, &HashSet::new());
        let instances = ParameterInstances {
            known,
            targets: Targets::default(),
        };
        let read = instances.instanced(&Type::Parameter(linked_parameter()));
        assert_eq!(read, vec![text(), Type::Int(IntType::U8)]);
    }

    #[test]
    fn a_linked_function_named_bare_or_never_called_keeps_what_it_says() {
        let parameters = HashMap::from([(linked_function(), vec![linked_parameter()])]);
        let named = HashSet::from([linked_function()]);
        let known = called_instances(parameters.clone(), &[], &named);
        let instances = ParameterInstances {
            known,
            targets: Targets::default(),
        };
        let read = Type::Parameter(linked_parameter());
        assert_eq!(instances.instanced(&read), vec![read.clone()]);
        let uncalled = ParameterInstances {
            known: called_instances(parameters, &[], &HashSet::new()),
            targets: Targets::default(),
        };
        assert!(uncalled.instanced(&read).is_empty());
    }

    #[test]
    fn a_read_at_a_known_parameter_is_read_at_each_instance() {
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), vec![Type::Int(IntType::U8), text()])]),
            targets: Targets::default(),
        };
        let read = instances.instanced(&slice_of(Type::Parameter(parameter(0))));
        assert_eq!(read.len(), 2);
        assert!(read.contains(&slice_of(Type::Int(IntType::U8))));
        assert!(read.contains(&slice_of(text())));
    }

    #[test]
    fn an_instance_made_of_another_parameter_is_followed_to_its_instances() {
        let instances = ParameterInstances {
            known: HashMap::from([
                (parameter(0), vec![vector_of(Type::Parameter(parameter(1)))]),
                (parameter(1), vec![Type::Bool]),
            ]),
            targets: Targets::default(),
        };
        let read = instances.instanced(&slice_of(Type::Parameter(parameter(0))));
        assert_eq!(read, vec![slice_of(vector_of(Type::Bool))]);
    }

    #[test]
    fn a_read_at_an_unknown_parameter_stays_as_it_is() {
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), vec![Type::Bool])]),
            targets: Targets::default(),
        };
        let read = slice_of(Type::Parameter(parameter(1)));
        assert_eq!(instances.instanced(&read), vec![read]);
    }

    #[test]
    fn a_parameter_of_a_function_nothing_calls_is_read_at_nothing() {
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), Vec::new())]),
            targets: Targets::default(),
        };
        assert!(
            instances
                .instanced(&slice_of(Type::Parameter(parameter(0))))
                .is_empty()
        );
    }

    #[test]
    fn a_projection_an_instance_makes_of_known_types_is_read_as_the_type_it_is() {
        use crate::call::TraitId;
        use crate::generics::TraitRef;
        use crate::std_item::StdTrait;
        use crate::types::{AssociatedTypeId, StdAssociatedType};
        let target = |self_ty: Type| Type::Projection {
            trait_ref: Box::new(TraitRef::of_types(
                TraitId::Std(StdTrait::Deref),
                self_ty,
                Vec::new(),
            )),
            associated: AssociatedTypeId::Std(StdAssociatedType::Target),
        };
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), vec![vector_of(Type::Int(IntType::U8))])]),
            targets: Targets::default(),
        };
        let read = instances.instanced(&target(Type::Parameter(parameter(0))));
        assert_eq!(read, vec![slice_of(Type::Int(IntType::U8))]);
        // One of a type of no known target stays a projection, which may be any type.
        let unknown = target(Type::Bool);
        assert_eq!(instances.instanced(&unknown), vec![unknown]);
    }

    #[test]
    fn instances_without_end_leave_the_read_as_it_is() {
        // A function that calls itself at a vector of its parameter.
        let instances = ParameterInstances {
            known: HashMap::from([(
                parameter(0),
                vec![Type::Bool, vector_of(Type::Parameter(parameter(0)))],
            )]),
            targets: Targets::default(),
        };
        let read = slice_of(Type::Parameter(parameter(0)));
        assert_eq!(instances.instanced(&read), vec![read]);
    }

    #[test]
    fn a_pointer_made_at_a_known_parameter_is_refused_only_where_an_instance_is_read() {
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), vec![text()])]),
            targets: Targets::default(),
        };
        let span = SpanId {
            krate: CrateKey(1),
            index: 0,
        };
        let made = Type::Parameter(parameter(0));
        let mut other = Addresses::of(&Addressed::default(), vec![Type::Int(IntType::U32)]);
        other.unplaced(made.clone(), span);
        other.instance(&instances);
        assert!(other.refused().is_empty());
        let mut instanced = Addresses::of(&Addressed::default(), vec![text()]);
        instanced.unplaced(made.clone(), span);
        instanced.instance(&instances);
        assert_eq!(instanced.refused(), vec![made.clone()]);
        // Unknown, it may be any type.
        let mut unknown = Addresses::of(&Addressed::default(), vec![Type::Int(IntType::U32)]);
        unknown.unplaced(made.clone(), span);
        unknown.instance(&ParameterInstances::default());
        assert_eq!(unknown.refused(), vec![made]);
    }
}
