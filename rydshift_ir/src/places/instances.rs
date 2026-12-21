//! The types the crate's own code instances the type parameters of its free functions at. Generic
//! code that reads the address of a pointer to a parameter's type reads it at each of those types,
//! where the crate alone reaches the function and names them wherever it does; any other parameter
//! may stand for any type.

use std::collections::{HashMap, HashSet};

use crate::Crate;
use crate::body::Body;
use crate::call::{Call, CallItem};
use crate::expression::ExpressionKind;
use crate::generics::{GenericParamId, GenericParamKind};
use crate::item::{Code, Item};
use crate::symbol::SymbolId;
use crate::types::Type;
use crate::walk_ref::visit_expression;

/// How many types one read may stand for before it is kept as it is: a function that calls itself
/// at a type made of its parameter has no end of them.
const MOST_INSTANCES: usize = 256;

/// The types each type parameter of a free function of the crate is instanced at.
#[derive(Default)]
pub struct ParameterInstances {
    /// Those of the functions only the crate calls, and only where it names their arguments.
    known: HashMap<GenericParamId, Vec<Type>>,
}

impl ParameterInstances {
    /// The instances `krate`'s bodies name of the type parameters of its free functions.
    pub fn of(krate: &Crate) -> Self {
        let items = || krate.modules.iter().flat_map(|module| module.items.iter());
        let mut parameters: HashMap<SymbolId, Vec<GenericParamId>> = HashMap::new();
        for item in items() {
            if let Item::Function(function) = item
                && !function.reachable
                && matches!(function.code, Code::Body { .. })
            {
                let types: Vec<GenericParamId> = function
                    .generics
                    .params
                    .iter()
                    .filter(|param| matches!(param.kind, GenericParamKind::Type))
                    .map(|param| param.id.clone())
                    .collect();
                if !types.is_empty() {
                    parameters.insert(function.symbol, types);
                }
            }
        }
        let mut found: HashMap<GenericParamId, Vec<Type>> = HashMap::new();
        let mut unknown: HashSet<SymbolId> = HashSet::new();
        let mut called = |call: &Call| {
            let CallItem::Function(symbol) = &call.item else {
                return;
            };
            let Some(params) = parameters.get(symbol) else {
                return;
            };
            if params.len() != call.type_arguments.len() {
                unknown.insert(*symbol);
                return;
            }
            for (param, argument) in params.iter().zip(&call.type_arguments) {
                let instances = found.entry(param.clone()).or_default();
                if !instances.contains(argument) {
                    instances.push(argument.clone());
                }
            }
        };
        let mut named = HashSet::new();
        for body in items().flat_map(bodies) {
            visit_expression(&body.value, &mut |expression| match &expression.kind {
                ExpressionKind::Call { call, .. } | ExpressionKind::Function(call) => called(call),
                // A function named bare is handed on as it is, at arguments not written here.
                ExpressionKind::Item(symbol) => {
                    named.insert(*symbol);
                }
                _ => {}
            });
        }
        unknown.extend(named);
        let known = parameters
            .into_iter()
            .filter(|(symbol, _)| !unknown.contains(symbol))
            .flat_map(|(_, params)| params)
            .map(|param| {
                let instances = found.remove(&param).unwrap_or_default();
                (param, instances)
            })
            .collect();
        ParameterInstances { known }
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

    use super::ParameterInstances;
    use crate::generics::{GenericParamId, ParamOwner};
    use crate::std_item::StdType;
    use crate::symbol::{CrateKey, SymbolId};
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

    #[test]
    fn a_read_at_a_known_parameter_is_read_at_each_instance() {
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), vec![Type::Int(IntType::U8), text()])]),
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
        };
        let read = instances.instanced(&slice_of(Type::Parameter(parameter(0))));
        assert_eq!(read, vec![slice_of(vector_of(Type::Bool))]);
    }

    #[test]
    fn a_read_at_an_unknown_parameter_stays_as_it_is() {
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), vec![Type::Bool])]),
        };
        let read = slice_of(Type::Parameter(parameter(1)));
        assert_eq!(instances.instanced(&read), vec![read]);
    }

    #[test]
    fn a_parameter_of_a_function_nothing_calls_is_read_at_nothing() {
        let instances = ParameterInstances {
            known: HashMap::from([(parameter(0), Vec::new())]),
        };
        assert!(
            instances
                .instanced(&slice_of(Type::Parameter(parameter(0))))
                .is_empty()
        );
    }

    #[test]
    fn instances_without_end_leave_the_read_as_it_is() {
        // A function that calls itself at a vector of its parameter.
        let instances = ParameterInstances {
            known: HashMap::from([(
                parameter(0),
                vec![Type::Bool, vector_of(Type::Parameter(parameter(0)))],
            )]),
        };
        let read = slice_of(Type::Parameter(parameter(0)));
        assert_eq!(instances.instanced(&read), vec![read]);
    }
}
