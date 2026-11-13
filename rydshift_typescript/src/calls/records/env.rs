//! The namespaces of the records of `std::env`'s types: its errors and its iterators.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::types::Type;

use super::super::super::runtime::RuntimeValue;

/// Each type of `std::env` and the namespace of its records.
const NAMESPACES: [(StdType, RuntimeValue); 7] = [
    (StdType::Env(EnvType::VarError), RuntimeValue::VarError),
    (StdType::Env(EnvType::JoinPathsError), RuntimeValue::JoinPathsError),
    (StdType::Iterated(StdIterator::Args), RuntimeValue::EnvArgs),
    (StdType::Iterated(StdIterator::ArgsOs), RuntimeValue::EnvArgsOs),
    (StdType::Iterated(StdIterator::Vars), RuntimeValue::EnvVars),
    (StdType::Iterated(StdIterator::VarsOs), RuntimeValue::EnvVarsOs),
    (StdType::Iterated(StdIterator::SplitPaths), RuntimeValue::SplitPaths),
];

/// The namespace of the records of a type of `std::env`.
pub(crate) fn env_namespace(ty: &Type) -> Option<RuntimeValue> {
    let Type::Std(standard, _) = ty.peel_references() else {
        return None;
    };
    NAMESPACES
        .iter()
        .find(|(held, _)| held == standard)
        .map(|(_, namespace)| *namespace)
}
