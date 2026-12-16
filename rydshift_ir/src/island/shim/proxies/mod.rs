//! The host proxies of a generic island function's export: a type for each of the function's
//! slots, written inside the export, which holds a value of the program's by its entry and
//! implements each trait the slot's bounds require by calling the program's own implementation
//! through the host (`docs/whitepaper/generic-islands.md`). Every proxy is generic over the
//! function's lifetimes, which the export instantiates it at, and a proxy of an island value
//! method's function over the island value's slot types too (`mentions`).

use super::super::classification::crossing::{Access, HeldFor};
use super::super::classification::homes::Safety;
use super::super::classification::proxies::{
    Implemented, IslandValueParameter, Proxies, ProxyImpl,
};
use super::{SUPPORT_MODULE, WIRE_MODULE};
use generics::{
    Bounded, Within, copied, declared, generics, impl_generics, made, marked, proxy_name,
    proxy_type,
};
use mentions::{MENTION, generic, impl_over_mentions, mention_names};
use method::proxy_method;

mod generics;
mod kept;
mod mentions;
mod method;

/// The module the proxies of the export whose function is `function` are written in, named by
/// the function, as the export's own name need be no identifier.
pub fn proxies_module(function: &str) -> String {
    format!("__rydshift_proxies_{function}")
}

/// The proxies of the export whose function is `function`, written in the module at `module`, as
/// code anywhere in the crate names them.
pub fn proxies_path(module: &str, function: &str) -> String {
    format!(
        "{module}::{}::{}",
        super::EXPORTS_MODULE,
        proxies_module(function)
    )
}

/// The entry of the implementations of the slot at `slot` of the call the export at `proxies`
/// is in, as `proxies_path` gives that export's proxies.
pub fn slot_types(proxies: &str, slot: usize) -> String {
    format!("{proxies}::{TYPES}.get()[{slot}]")
}

/// The types an island value's table is made at: the island's type, then each slot type its
/// family names, then the island's type of each sibling.
fn made_at(value: &IslandValueParameter) -> String {
    std::iter::once(value.parameter.as_str())
        .chain(
            value
                .mentioned
                .iter()
                .map(|mentioned| mentioned.ty.as_str()),
        )
        .chain(value.siblings.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The entries of the implementations of each slot an island value's family names, which its
/// table keeps, or nothing where it names none.
fn mentioned_types(value: &IslandValueParameter) -> String {
    if value.mentioned.is_empty() {
        return String::new();
    }
    let entries: Vec<String> = value
        .mentioned
        .iter()
        .map(|mentioned| format!("{TYPES}.get()[{}]", mentioned.slot))
        .collect();
    format!("[{}]", entries.join(", "))
}

/// The thread-local that holds the entry of each type parameter's implementations for the call:
/// a method with no receiver is called by it.
const TYPES: &str = "__RYDSHIFT_TYPES";

/// The items the export of a function with `proxies` declares before it reads its arguments:
/// each proxy, each impl, and where the entries of the slots' implementations are kept for the
/// call.
pub(super) fn proxy_items(proxies: &Proxies) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let count = proxies.slots.len();
    let mut items = format!(
        "crate::__rydshift_extern_std::thread_local! {{ pub(crate) static {TYPES}: crate::__rydshift_extern_core::cell::Cell<[u64; {count}]> = const {{ crate::__rydshift_extern_core::cell::Cell::new([0; {count}]) }}; }} pub(crate) struct __RydshiftTypes(pub(crate) [u64; {count}]); impl crate::__rydshift_extern_core::ops::Drop for __RydshiftTypes {{ fn drop(&mut self) {{ {TYPES}.set(self.0); }} }} "
    );
    for (index, slot) in proxies.slots.iter().enumerate() {
        let declared = declared(proxies, index);
        let generics = impl_generics(proxies, index, Bounded::Bare);
        let proxy = proxy_type(proxies, index);
        let name = proxy_name(index);
        // A lifetime or a mention the proxy holds nothing of is still one of its parameters. One
        // generic over the mentions is laid out as what it holds, whatever they are, so its table
        // reads a reference to it at the island value's types.
        let (layout, phantom) = if marked(proxies, index) {
            let mut marked: Vec<String> = proxies
                .lifetimes
                .iter()
                .map(|lifetime| format!("&{lifetime} ()"))
                .collect();
            if generic(proxies, index) {
                marked.extend(
                    mention_names(proxies)
                        .iter()
                        .map(|mention| format!("fn() -> {mention}")),
                );
            }
            let layout = if generic(proxies, index) {
                "#[repr(transparent)] "
            } else {
                ""
            };
            (
                layout,
                format!(
                    ", pub(crate) crate::__rydshift_extern_core::marker::PhantomData<({},)>",
                    marked.join(", ")
                ),
            )
        } else {
            ("", String::new())
        };
        let support = format!("crate::{SUPPORT_MODULE}");
        let released = format!(
            "impl{generics} crate::__rydshift_extern_core::ops::Drop for {proxy} {{ fn drop(&mut self) {{ match self.0.release() {{ crate::__rydshift_extern_core::result::Result::Ok(()) => {{}} crate::__rydshift_extern_core::result::Result::Err({wire}::proxy::Called::Panicked {{ panic, message }}) => {support}::program_panicked(panic, message), crate::__rydshift_extern_core::result::Result::Err(failure) => {support}::host_broke(&failure) }} }} }} "
        );
        let (hold, released, moved, renewed) = if copied(proxies, index) {
            (
                "Shown",
                format!(
                    "impl{generics} crate::__rydshift_extern_core::marker::Copy for {proxy} {{}} "
                ),
                format!("{wire}::proxy::Held::lent(self.0.entry())"),
                "fn renew(&mut self) { self.0.renew(); } ",
            )
        } else {
            ("Held", released, "self.0.moved()".to_owned(), "")
        };
        items.push_str(&format!(
            "{layout}{visibility} struct {name}{declared}(pub(crate) {wire}::proxy::{hold}{phantom}); {released}",
            visibility = proxies.visibility
        ));
        // A value of the slot inside another crosses as its entry: lent where it is written,
        // given up where it is given, and owned where it is read. One inside a copy of what the
        // program lent goes back to the program with the copy.
        let decoded = made(
            proxies,
            index,
            &format!("{wire}::proxy::Held::owned({wire}::Decode::decode(input)?)"),
            Within::Call,
        );
        let of = made(proxies, index, "held", Within::Call);
        let held_generics = match generics.strip_prefix('<') {
            Some(rest) => format!("<'__rydshift_held, {rest}"),
            None => "<'__rydshift_held>".to_owned(),
        };
        items.push_str(&format!(
            "impl{generics} {wire}::Encode for {proxy} {{ fn encode(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {wire}::Encode::encode(&self.0.entry(), output) }} }} impl{generics} {wire}::Give for {proxy} {{ fn give(self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> crate::__rydshift_extern_core::result::Result<(), {wire}::TooLong> {{ {wire}::Encode::encode(&self.0.given_entry(), output) }} }} impl{generics} {wire}::Decode for {proxy} {{ fn decode(input: &mut {wire}::Input<'_>) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ crate::__rydshift_extern_core::result::Result::Ok({decoded}) }} }} impl{held_generics} {wire}::lend::Lent<'__rydshift_held> for {proxy} {{ fn lend(input: &mut {wire}::Input<'_>, _held: &'__rydshift_held {wire}::lend::Held) -> crate::__rydshift_extern_core::result::Result<Self, {wire}::Malformed> {{ <Self as {wire}::Decode>::decode(input) }} }} impl{generics} {wire}::Forget for {proxy} {{ fn forget(self) {{ self.0.given_entry(); }} }} impl{generics} {wire}::proxy::Proxy for {proxy} {{ fn entry(&self) -> u64 {{ self.0.entry() }} fn given_entry(&self) -> u64 {{ self.0.given_entry() }} fn moved(&self) -> {wire}::proxy::Held {{ {moved} }} fn of(held: {wire}::proxy::Held) -> Self {{ {of} }} fn types() -> u64 {{ {TYPES}.get()[{index}] }} {renewed}}} "
        ));
        for implementation in &slot.implementations {
            items.push_str(&proxy_impl(proxies, index, implementation));
        }
    }
    items
}

/// The statements that read the entries of the slots' implementations, first of what the host
/// wrote, and keep them for the call, restoring those of a call around it as it ends.
pub(super) fn types_read(proxies: &Proxies) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    if proxies.is_empty() {
        return String::new();
    }
    format!(
        "let types: [u64; {count}] = {wire}::Decode::decode(&mut input)?; let _types = __RydshiftTypes({TYPES}.replace(types)); ",
        count = proxies.slots.len()
    )
}

/// The argument the export hands the function for the program's value at `entry`, a local
/// holding its entry, of the slot at `slot`.
pub(super) fn proxy_argument(
    proxies: &Proxies,
    (slot, access, held): (usize, Access, HeldFor),
    entry: &str,
) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    match access {
        // What the call gives borrows the proxy, which is kept with its entry for as long.
        Access::Shared if held == HeldFor::Values => format!(
            "unsafe {{ {wire}::kept::keep_shared({}) }}",
            made(
                proxies,
                slot,
                &format!("{wire}::proxy::Held::kept({entry})"),
                Within::Call
            )
        ),
        Access::Moved | Access::Copied => made(
            proxies,
            slot,
            &format!("{wire}::proxy::Held::owned({entry})"),
            Within::Call,
        ),
        Access::Shared => format!(
            "&{}",
            made(
                proxies,
                slot,
                &format!("{wire}::proxy::Held::lent({entry})"),
                Within::Call
            )
        ),
        // The function may put another value in the place, which the host is told of.
        Access::Mutable => format!(
            "{wire}::places::Place::of({}).lend()",
            made(
                proxies,
                slot,
                &format!("{wire}::proxy::Held::owned({entry})"),
                Within::Call
            )
        ),
    }
}

fn proxy_impl(proxies: &Proxies, slot: usize, implementation: &ProxyImpl) -> String {
    // A proxy generic over the mentions names each mention's value as the mention, and each
    // other proxy at them.
    let (implementation, within) = if generic(proxies, slot) {
        (
            &impl_over_mentions(proxies, implementation),
            Within::Mentions,
        )
    } else {
        (implementation, Within::Call)
    };
    let unsafety = match implementation.safety {
        Safety::Safe => "",
        Safety::Unsafe => "unsafe ",
    };
    let mut body = String::new();
    for (name, ty) in &implementation.associated {
        body.push_str(&format!("type {name} = {ty}; "));
    }
    for method in &implementation.methods {
        body.push_str(&proxy_method(proxies, slot, method, within));
    }
    let (generics, implemented) = match &implementation.implemented {
        Implemented::Proxy => (
            impl_generics(proxies, slot, Bounded::Traits),
            proxy_type(proxies, slot),
        ),
        // An impl for a type of no slot is generic over the mentions where it names them.
        Implemented::Type { ty }
            if within == Within::Mentions
                && (ty.contains(MENTION) || implementation.trait_path.contains(MENTION)) =>
        {
            (impl_generics(proxies, slot, Bounded::Traits), ty.clone())
        }
        Implemented::Type { ty } => (generics(proxies), ty.clone()),
    };
    format!(
        "{unsafety}impl{generics} {trait_path} for {implemented} {{ {body}}} ",
        trait_path = implementation.trait_path,
    )
}

/// The receiver of type `ty` as `self` is written for it: `&'a mut self` for `&'a mut T`.
pub(super) fn receiver_sugar(ty: &str) -> String {
    let Some(referred) = ty.strip_prefix('&') else {
        return "self".to_owned();
    };
    let (lifetime, rest) = match referred.strip_prefix('\'') {
        Some(named) => {
            let (name, rest) = named.split_once(' ').unwrap_or((named, ""));
            (format!("'{name} "), rest)
        }
        None => (String::new(), referred),
    };
    let mutable = if rest.trim_start().starts_with("mut ") {
        "mut "
    } else {
        ""
    };
    format!("&{lifetime}{mutable}self")
}
