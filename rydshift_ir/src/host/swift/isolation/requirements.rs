//! The requirements generic code asks of a type that conforms to a protocol of the platform's
//! itself. The witness of such a type is no actor's, so a requirement says where it runs: on the
//! main actor where the proofs it takes are the main thread's, or where a method that meets it does.

use std::collections::BTreeSet;

use super::{Held, Node, NodeKind, holds};
use crate::Crate;
use crate::call::TraitId;
use crate::host::HostProtocol;
use crate::host::swift::conformance::ConformanceKind;
use crate::item::{Item, Trait};
use crate::symbol::SymbolId;
use crate::types::Type;

/// Whether `trait_item` stands for a protocol of the platform's that a type conforms to itself.
pub(super) fn conforms_itself(trait_item: &Trait) -> bool {
    matches!(&trait_item.host, Some(HostProtocol::Swift(conformance))
        if conformance.kind == ConformanceKind::Direct)
}

/// The node of each requirement of `trait_item`, where a type conforms to its protocol itself.
pub(super) fn requirement_nodes<'ir>(
    krate: &'ir Crate,
    items: &[&'ir Item],
    trait_item: &'ir Trait,
    bound: &BTreeSet<SymbolId>,
) -> Vec<Node<'ir>> {
    if !conforms_itself(trait_item) {
        return Vec::new();
    }
    let Some(HostProtocol::Swift(conformance)) = &trait_item.host else {
        return Vec::new();
    };
    let name = |symbol: SymbolId| krate.symbols.get(symbol).map(|symbol| symbol.name.as_str());
    let held = |ty: &Type| holds(ty, Held::Bound, bound);
    trait_item
        .methods
        .iter()
        .filter(|method| {
            conformance
                .requirements
                .iter()
                .any(|requirement| requirement.method == method.symbol)
        })
        .map(|method| Node {
            symbol: method.symbol,
            kind: NodeKind::Requirement,
            itself: method.params.iter().any(held) || held(&method.output),
            named: items
                .iter()
                .filter_map(|item| {
                    if let Item::Impl(implementation) = item
                        && implementation.trait_ref.as_ref().is_some_and(|trait_ref| {
                            trait_ref.trait_id == TraitId::User(trait_item.symbol)
                        })
                    {
                        Some(implementation)
                    } else {
                        None
                    }
                })
                .flat_map(|implementation| &implementation.functions)
                .filter(|function| name(function.symbol) == name(method.symbol))
                .map(|function| function.symbol)
                .collect(),
            asked: BTreeSet::new(),
        })
        .collect()
}
