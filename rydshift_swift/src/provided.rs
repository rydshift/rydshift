//! The provided methods of the iterator traits an impl may write its own of, as Swift reaches
//! them through a bound.

use rydshift_ir::provided::ProvidedMethod;

/// The provided methods the runtime's holders reach an impl's own of themselves, through the
/// requirements of the runtime's iterator witnesses in the runtime's convention
/// (`items/folds.rs`), wherever a call of them is made. Every other one a call through a bound
/// reaches by the requirement in the trait's own convention (`items/impls/adapted.rs`,
/// `calls/provided/`).
pub(crate) const CARRIED: [ProvidedMethod; 19] = [
    ProvidedMethod::SizeHint,
    ProvidedMethod::Count,
    ProvidedMethod::Last,
    ProvidedMethod::Nth,
    ProvidedMethod::Fold,
    ProvidedMethod::TryFold,
    ProvidedMethod::ForEach,
    ProvidedMethod::Any,
    ProvidedMethod::All,
    ProvidedMethod::Find,
    ProvidedMethod::Position,
    ProvidedMethod::FindMap,
    ProvidedMethod::Reduce,
    ProvidedMethod::MaxBy,
    ProvidedMethod::MinBy,
    ProvidedMethod::NthBack,
    ProvidedMethod::Rfold,
    ProvidedMethod::TryRfold,
    ProvidedMethod::Len,
];

/// The provided methods whose declaration bounds a type parameter by `Try`, which Swift has no
/// witness of: an impl's own of one is refused where a call through a bound reaches it.
pub(crate) const UNWITNESSED: [ProvidedMethod; 4] = [
    ProvidedMethod::TryForEach,
    ProvidedMethod::TryCollect,
    ProvidedMethod::TryReduce,
    ProvidedMethod::TryFind,
];
