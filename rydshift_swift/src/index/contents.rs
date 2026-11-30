//! The proofs by which types the crate's code holds conform to protocols of Swift's themselves:
//! those its calls hand on and its impls' requirements give, which say how a type named apart from
//! either, as the argument of a structure of the platform's, conforms.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use rydshift_ir::Crate;
use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::host::HostProtocol;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::item::{Item, Trait};
use rydshift_ir::references::{References, item_symbols};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

/// The proof of each type by each trait that stands for such a protocol.
pub(super) type Contents = HashMap<(SymbolId, Type), Proof>;

struct Collected {
    /// The traits that stand for such a protocol.
    traits: BTreeSet<SymbolId>,
    contents: Contents,
}

impl Collected {
    fn proof(&mut self, proof: &Proof) {
        if let TraitId::User(symbol) = proof.trait_ref.trait_id
            && self.traits.contains(&symbol)
        {
            self.contents
                .entry((symbol, proof.trait_ref.self_ty.clone()))
                .or_insert_with(|| proof.clone());
        }
        for nested in &proof.nested {
            self.proof(nested);
        }
    }
}

impl References for Collected {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn call(&mut self, call: &Call) {
        for proof in &call.proofs {
            self.proof(proof);
        }
    }

    fn function_value(&mut self, call: &Call) {
        self.call(call);
    }
}

/// Those of `krate`, of `traits`, its own and its links'.
pub(super) fn contents(krate: &Crate, traits: &BTreeMap<SymbolId, &Trait>) -> Contents {
    let traits: BTreeSet<SymbolId> = traits
        .values()
        .filter(|trait_item| {
            matches!(&trait_item.host, Some(HostProtocol::Swift(conformance))
                if conformance.kind == ConformanceKind::Direct)
        })
        .map(|trait_item| trait_item.symbol)
        .collect();
    let mut collected = Collected {
        traits,
        contents: Contents::new(),
    };
    if collected.traits.is_empty() {
        return collected.contents;
    }
    for item in krate.modules.iter().flat_map(|module| &module.items) {
        item_symbols(item, &mut collected);
        if let Item::Impl(implementation) = item {
            for proof in &implementation.given {
                collected.proof(proof);
            }
        }
    }
    collected.contents
}
