//! What each function's body says of the main actor, which a crate writes for the crates that
//! link it: they hold its functions as declarations, and read this in place of the bodies they do
//! not hold.

use std::collections::{BTreeMap, BTreeSet};

use super::{Held, Node, NodeKind, field_types, function_node, holds};
use crate::Crate;
use crate::adt::Adt;
use crate::item::{Code, Function, Item};
use crate::symbol::SymbolId;

/// What a function's body says of the main actor: the items it names, the methods of traits it
/// calls, and whether what it takes, holds or calls puts it there whatever else does.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct BodyDigest {
    pub(super) named: BTreeSet<SymbolId>,
    pub(super) asked: BTreeSet<SymbolId>,
    pub(super) itself: bool,
}

/// What the analysis knows before it walks an item: the types bound to the main thread, and the
/// digest of each function a linked crate's declarations hold.
pub(super) struct Known<'ir> {
    pub(super) bound: BTreeSet<SymbolId>,
    digests: BTreeMap<SymbolId, &'ir BodyDigest>,
}

impl<'ir> Known<'ir> {
    pub(super) fn of(krate: &'ir Crate) -> Self {
        Known {
            bound: bound_types(krate),
            digests: krate
                .linked
                .iter()
                .flat_map(|linked| &linked.digests)
                .map(|(symbol, digest)| (*symbol, digest))
                .collect(),
        }
    }

    /// The node of `function`, held as its declaration, from its digest.
    pub(super) fn declared(&self, function: &Function, kind: NodeKind<'ir>) -> Option<Node<'ir>> {
        let Code::Declared { .. } = function.code else {
            return None;
        };
        let digest = self.digests.get(&function.symbol)?;
        Some(Node {
            symbol: function.symbol,
            kind,
            itself: digest.itself,
            named: digest.named.clone(),
            asked: digest.asked.clone(),
        })
    }

    /// What the bodies of `functions` held as declarations name, and the methods they call.
    pub(super) fn declared_names(
        &self,
        functions: &[Function],
    ) -> (BTreeSet<SymbolId>, BTreeSet<SymbolId>) {
        let digests = functions
            .iter()
            .filter(|function| matches!(function.code, Code::Declared { .. }))
            .filter_map(|function| self.digests.get(&function.symbol));
        let mut named = BTreeSet::new();
        let mut asked = BTreeSet::new();
        for digest in digests {
            named.extend(digest.named.iter().copied());
            asked.extend(digest.asked.iter().copied());
        }
        (named, asked)
    }
}

/// The digest of each function of `krate`'s own modules that has a body.
pub fn digests(krate: &Crate) -> Vec<(SymbolId, BodyDigest)> {
    let known = Known::of(krate);
    let functions = krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .flat_map(|item| -> Box<dyn Iterator<Item = &Function> + '_> {
            match item {
                Item::Function(function) => Box::new(std::iter::once(function)),
                Item::Impl(implementation) => Box::new(implementation.functions.iter()),
                Item::Trait(trait_item) => Box::new(
                    trait_item
                        .methods
                        .iter()
                        .filter_map(|method| method.default.as_ref()),
                ),
                Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => {
                    Box::new(std::iter::empty())
                }
            }
        });
    functions
        .filter_map(|function| match &function.code {
            Code::Body { .. } => {
                let node = function_node(function, None, &known);
                Some((
                    function.symbol,
                    BodyDigest {
                        named: node.named,
                        asked: node.asked,
                        itself: node.itself,
                    },
                ))
            }
            // A body the session wrote out says what it said where it kept what it says.
            Code::Declared { held: Some(_), .. } => krate
                .held
                .facts(function.symbol)
                .map(|facts| (function.symbol, facts.digest(&known.bound))),
            Code::Declared { held: None, .. } | Code::Island(_) => None,
        })
        .collect()
}

/// The structs and enums whose values are bound to the main thread by what their fields hold: of
/// the crates `krate` links, as each recorded its own, and of its own modules.
pub fn bound_types(krate: &Crate) -> BTreeSet<SymbolId> {
    let adts: Vec<&Adt> = krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .filter_map(|item| {
            if let Item::Adt(adt) = item {
                Some(adt)
            } else {
                None
            }
        })
        .collect();
    let mut bound: BTreeSet<SymbolId> = krate
        .linked
        .iter()
        .flat_map(|linked| linked.bound.iter().copied())
        .collect();
    loop {
        let mut grew = false;
        for adt in &adts {
            if !bound.contains(&adt.symbol)
                && field_types(adt).any(|ty| holds(ty, Held::Bound, &bound))
            {
                grew |= bound.insert(adt.symbol);
            }
        }
        if !grew {
            return bound;
        }
    }
}
