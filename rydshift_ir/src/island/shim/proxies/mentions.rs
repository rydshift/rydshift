//! The proxies of the island function of an island value's method, where the island value's
//! family names slot types of the call that gave it (its mentions). Every proxy of another slot
//! is generic over them, so that its table calls the method at the island value's own types,
//! whose values the program holds in that call's slots (`docs/whitepaper/generic-islands.md`).

use super::super::super::classification::proxies::{
    Implemented, IslandValueParameter, Kept, Proxies, ProxyImpl, ProxyInput, ProxyMethod,
    ProxyOutput,
};

/// What every proxy's name starts with, before its slot's place.
const PROXY: &str = "__RydshiftProxy";

/// What the parameter of each mention is named, before its place in the family's order.
pub(super) const MENTION: &str = "__RydshiftMention";

/// The parameter of the mention at `index`.
pub(super) fn mention_name(index: usize) -> String {
    format!("{MENTION}{index}")
}

/// The parameter of each mention, in the family's order.
pub(super) fn mention_names(proxies: &Proxies) -> Vec<String> {
    (0..proxies.mentions.len()).map(mention_name).collect()
}

/// The place among the mentions of the slot at `slot`, where it is one.
pub(super) fn mention_of(proxies: &Proxies, slot: usize) -> Option<usize> {
    proxies.mentions.iter().position(|mention| *mention == slot)
}

/// Whether the proxy of the slot at `slot` is generic over the mentions.
pub(super) fn generic(proxies: &Proxies, slot: usize) -> bool {
    !proxies.mentions.is_empty() && mention_of(proxies, slot).is_none()
}

/// `text`, a type as the export names it, as a generic proxy's items name it: each mention's
/// proxy as the mention's parameter, and each other proxy at the mentions.
pub(super) fn over_mentions(proxies: &Proxies, text: &str) -> String {
    let mut written = String::new();
    let mut rest = text;
    while let Some((before, from)) = rest.split_once(PROXY) {
        written.push_str(before);
        let digits = from.len().saturating_sub(
            from.trim_start_matches(|character: char| character.is_ascii_digit())
                .len(),
        );
        let Some((number, tail)) = from.split_at_checked(digits) else {
            written.push_str(PROXY);
            rest = from;
            continue;
        };
        let Ok(slot) = number.parse::<usize>() else {
            written.push_str(PROXY);
            rest = from;
            continue;
        };
        let (arguments, tail) = generic_arguments(tail);
        match mention_of(proxies, slot) {
            Some(index) => written.push_str(&mention_name(index)),
            None => {
                let mut named: Vec<String> = arguments.map(str::to_owned).into_iter().collect();
                named.extend(mention_names(proxies));
                written.push_str(&format!("{PROXY}{number}<{}>", named.join(", ")));
            }
        }
        rest = tail;
    }
    written.push_str(rest);
    written
}

/// The arguments inside the `<..>` that `text` starts with, if it starts with one, and what
/// follows it.
fn generic_arguments(text: &str) -> (Option<&str>, &str) {
    let Some(inside) = text.strip_prefix('<') else {
        return (None, text);
    };
    let mut depth = 0_usize;
    let mut previous = ' ';
    for (at, character) in inside.char_indices() {
        match character {
            '<' => depth = depth.saturating_add(1),
            // A function type's arrow closes nothing.
            '>' if previous == '-' => {}
            '>' if depth == 0 => {
                let after = at.saturating_add(character.len_utf8());
                return match (inside.get(..at), inside.get(after..)) {
                    (Some(arguments), Some(tail)) => (Some(arguments), tail),
                    _ => (None, text),
                };
            }
            '>' => depth = depth.saturating_sub(1),
            _ => {}
        }
        previous = character;
    }
    (None, text)
}

/// `implementation` as an impl for a generic proxy names what it names.
pub(super) fn impl_over_mentions(proxies: &Proxies, implementation: &ProxyImpl) -> ProxyImpl {
    let over = |text: &str| over_mentions(proxies, text);
    ProxyImpl {
        trait_path: over(&implementation.trait_path),
        implemented: match &implementation.implemented {
            Implemented::Proxy => Implemented::Proxy,
            Implemented::Type { ty } => Implemented::Type { ty: over(ty) },
        },
        safety: implementation.safety,
        associated: implementation
            .associated
            .iter()
            .map(|(name, ty)| (name.clone(), over(ty)))
            .collect(),
        methods: implementation
            .methods
            .iter()
            .map(|method| method_over_mentions(proxies, method))
            .collect(),
    }
}

fn method_over_mentions(proxies: &Proxies, method: &ProxyMethod) -> ProxyMethod {
    let over = |text: &str| over_mentions(proxies, text);
    ProxyMethod {
        generics: over(&method.generics),
        where_clause: over(&method.where_clause),
        island_values: method
            .island_values
            .iter()
            .map(|value| IslandValueParameter {
                parameter: value.parameter.clone(),
                island_value: value.island_value.clone(),
                values: value.values.clone(),
                mentioned: value
                    .mentioned
                    .iter()
                    .map(|mentioned| {
                        let mut mentioned = mentioned.clone();
                        mentioned.ty = over(&mentioned.ty);
                        mentioned
                    })
                    .collect(),
                siblings: value.siblings.iter().map(|sibling| over(sibling)).collect(),
            })
            .collect(),
        inputs: method
            .inputs
            .iter()
            .map(|input| ProxyInput {
                ty: over(&input.ty),
                crossing: input.crossing,
                kept: input
                    .kept
                    .as_ref()
                    .map(|kept| kept_over_mentions(proxies, kept)),
            })
            .collect(),
        output: ProxyOutput {
            ty: over(&method.output.ty),
            crossing: method.output.crossing,
            kept: method
                .output
                .kept
                .as_ref()
                .map(|kept| kept_over_mentions(proxies, kept)),
        },
        ..method.clone()
    }
}

fn kept_over_mentions(proxies: &Proxies, kept: &Kept) -> Kept {
    let over = |text: &str| over_mentions(proxies, text);
    let inner = |kept: &Kept| Box::new(kept_over_mentions(proxies, kept));
    match kept {
        Kept::Owned { ty } => Kept::Owned { ty: over(ty) },
        Kept::Lent { lasting } => Kept::Lent { lasting: *lasting },
        Kept::Handle => Kept::Handle,
        Kept::Error => Kept::Error,
        Kept::IslandValue { table, ty } => Kept::IslandValue {
            table: table.clone(),
            ty: over(ty),
        },
        Kept::Option(value) => Kept::Option(inner(value)),
        Kept::Result(value, error) => Kept::Result(inner(value), inner(error)),
        Kept::Tuple(parts) => Kept::Tuple(
            parts
                .iter()
                .map(|part| kept_over_mentions(proxies, part))
                .collect(),
        ),
        Kept::Vec(element) => Kept::Vec(inner(element)),
        Kept::Slice(element) => Kept::Slice(inner(element)),
    }
}
