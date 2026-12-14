//! How the proxies and the impls for them are named and made, generic over the function's
//! lifetimes and, for a proxy of an island value method's function, over its mentions.

use super::super::super::classification::proxies::{Implemented, Proxies};
use super::super::WIRE_MODULE;
use super::mentions::{MENTION, generic, mention_names, mention_of, over_mentions};

/// What the items being written name a slot's proxy as: within the export's call, its own; within
/// a proxy generic over the mentions, a mention's parameter for a mention's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Within {
    Call,
    Mentions,
}

/// The proxy of the function's slot at `slot`, without its lifetimes.
pub(super) fn proxy_name(slot: usize) -> String {
    format!("__RydshiftProxy{slot}")
}

/// The generics of a proxy, or of an impl for one: the function's lifetimes.
pub(super) fn generics(proxies: &Proxies) -> String {
    if proxies.lifetimes.is_empty() {
        String::new()
    } else {
        format!("<{}>", proxies.lifetimes.join(", "))
    }
}

/// The generics a proxy of the slot at `slot` declares: the function's lifetimes, and each
/// mention for a proxy generic over them, the mention's own proxy where it is named without.
pub(super) fn declared(proxies: &Proxies, slot: usize) -> String {
    let mut parameters = proxies.lifetimes.clone();
    if generic(proxies, slot) {
        let lifetimes = generics(proxies);
        parameters.extend(
            mention_names(proxies)
                .into_iter()
                .zip(&proxies.mentions)
                .map(|(name, mention)| format!("{name} = {}{lifetimes}", proxy_name(*mention))),
        );
    }
    listed(&parameters)
}

/// What an impl for a proxy generic over the mentions asks of each.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Bounded {
    /// Nothing, as a `Drop` impl, which asks what its type asks.
    Bare,
    /// What its own slot's proxy implements, as a proxy: the slot's traits, which the call that
    /// gave the island value asks of the type the mention is.
    Traits,
}

/// The generics of an impl for a proxy of the slot at `slot`, each mention bound as `bounded` says.
pub(super) fn impl_generics(proxies: &Proxies, slot: usize, bounded: Bounded) -> String {
    let mut parameters = proxies.lifetimes.clone();
    if generic(proxies, slot) {
        parameters.extend(
            mention_names(proxies)
                .into_iter()
                .zip(&proxies.mentions)
                .map(|(name, mention)| match bounded {
                    Bounded::Bare => name,
                    Bounded::Traits => {
                        format!("{name}: {}", mention_traits(proxies, *mention).join(" + "))
                    }
                }),
        );
    }
    listed(&parameters)
}

/// What the proxy of the mention's slot at `slot` implements, as a mention's bound names it.
fn mention_traits(proxies: &Proxies, slot: usize) -> Vec<String> {
    let implemented = proxies
        .slots
        .get(slot)
        .into_iter()
        .flat_map(|found| &found.implementations)
        .filter(|implementation| matches!(implementation.implemented, Implemented::Proxy))
        .map(|implementation| over_mentions(proxies, &implementation.trait_path));
    std::iter::once(format!("crate::{WIRE_MODULE}::proxy::Proxy"))
        .chain(implemented)
        .collect()
}

/// The proxy of the slot at `slot` as its impls name it.
pub(super) fn proxy_type(proxies: &Proxies, slot: usize) -> String {
    format!(
        "{}{}",
        proxy_name(slot),
        impl_generics(proxies, slot, Bounded::Bare)
    )
}

/// `parameters` as generics are written, or nothing where there are none.
pub(super) fn listed(parameters: &[String]) -> String {
    if parameters.is_empty() {
        String::new()
    } else {
        format!("<{}>", parameters.join(", "))
    }
}

/// Whether the slot at `slot` is bound by `Copy`.
pub(super) fn copied(proxies: &Proxies, slot: usize) -> bool {
    proxies.slots.get(slot).is_some_and(|slot| slot.copied)
}

/// Whether a proxy of the slot at `slot` holds a marker of the parameters it holds nothing of.
pub(super) fn marked(proxies: &Proxies, slot: usize) -> bool {
    !proxies.lifetimes.is_empty() || generic(proxies, slot)
}

/// A proxy of the slot at `slot` over `held`, an expression of a `Held`, as code `within` names it.
pub(super) fn made(proxies: &Proxies, slot: usize, held: &str, within: Within) -> String {
    if within == Within::Mentions
        && let Some(index) = mention_of(proxies, slot)
    {
        return format!("<{MENTION}{index} as crate::{WIRE_MODULE}::proxy::Proxy>::of({held})");
    }
    let proxy = proxy_name(slot);
    let held = if copied(proxies, slot) {
        format!("crate::{WIRE_MODULE}::proxy::Shown::of({held})")
    } else {
        held.to_owned()
    };
    if marked(proxies, slot) {
        format!("{proxy}({held}, crate::__rydshift_extern_core::marker::PhantomData)")
    } else {
        format!("{proxy}({held})")
    }
}
