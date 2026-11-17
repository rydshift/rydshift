//! What each provided method's default reaches of the others, as Rust's defaults reach them
//! (`ProvidedMethod::calls`), where an impl's own of one then answers the call.

use rydshift_ir::provided::ProvidedMethod;

/// How a default reaches another provided method.
#[derive(Clone, Copy)]
pub(super) enum Through {
    /// With the same arguments: the two are declared alike.
    Same,
    /// With the arguments and the comparison the default makes of the witness the items are
    /// compared by.
    Comparing(Comparison),
    /// `map` of the call's closure, or of the key closure the default makes of it.
    Mapping(Mapped),
}

/// What closure a default hands `map`.
#[derive(Clone, Copy)]
pub(super) enum Mapped {
    /// `|x| (f(&x), x)`, of `max_by_key` and `min_by_key`, whose own type arguments are the key's
    /// and the closure's.
    Keyed,
    /// The closure itself, of `is_sorted_by_key`, whose own type arguments are the closure's and
    /// the key's.
    Itself,
}

/// The comparison of two items a default hands a method that takes one.
#[derive(Clone, Copy)]
pub(super) enum Comparison {
    Eq,
    PartialCmp,
    Cmp,
    LessOrEqual,
}

/// What the default makes of what the method it reaches gives.
#[derive(Clone, Copy)]
pub(super) enum Answer {
    Itself,
    Not,
    /// Whether it is one of these orderings.
    OneOf(&'static [&'static str]),
    /// Nothing: no impl's own `map` gives back a `Map`, which only the standard library builds,
    /// so the call never returns.
    Never,
}

/// A provided method a default reaches, as it reaches it.
pub(super) struct Fallback {
    pub(super) method: ProvidedMethod,
    pub(super) through: Through,
    pub(super) answer: Answer,
}

const fn fallback(method: ProvidedMethod, through: Through, answer: Answer) -> Fallback {
    Fallback {
        method,
        through,
        answer,
    }
}

const LESS: &[&str] = &["Less"];
const LESS_OR_EQUAL: &[&str] = &["Less", "Equal"];
const GREATER: &[&str] = &["Greater"];
const GREATER_OR_EQUAL: &[&str] = &["Greater", "Equal"];

/// `partial_cmp`, then `partial_cmp_by`, answered by whether the ordering is one of `orderings`.
const fn ordered(orderings: &'static [&'static str]) -> [Fallback; 2] {
    [
        fallback(
            ProvidedMethod::PartialCmp,
            Through::Same,
            Answer::OneOf(orderings),
        ),
        fallback(
            ProvidedMethod::PartialCmpBy,
            Through::Comparing(Comparison::PartialCmp),
            Answer::OneOf(orderings),
        ),
    ]
}

/// The methods whose default reaches one that takes what only the call has, in the order the
/// defaults reach them: `ne` is `!eq`, which is `eq_by` of `==`; `lt` and its kin are
/// `partial_cmp`, which is `partial_cmp_by`; `cmp` is `cmp_by`; `is_sorted` is `is_sorted_by`
/// of `<=`; and the keyed ones `map` the items first.
const FALLBACKS: [(ProvidedMethod, &[Fallback]); 12] = [
    (
        ProvidedMethod::Ne,
        &[
            fallback(ProvidedMethod::Eq, Through::Same, Answer::Not),
            fallback(
                ProvidedMethod::EqBy,
                Through::Comparing(Comparison::Eq),
                Answer::Not,
            ),
        ],
    ),
    (
        ProvidedMethod::Eq,
        &[fallback(
            ProvidedMethod::EqBy,
            Through::Comparing(Comparison::Eq),
            Answer::Itself,
        )],
    ),
    (ProvidedMethod::Lt, &ordered(LESS)),
    (ProvidedMethod::Le, &ordered(LESS_OR_EQUAL)),
    (ProvidedMethod::Gt, &ordered(GREATER)),
    (ProvidedMethod::Ge, &ordered(GREATER_OR_EQUAL)),
    (
        ProvidedMethod::PartialCmp,
        &[fallback(
            ProvidedMethod::PartialCmpBy,
            Through::Comparing(Comparison::PartialCmp),
            Answer::Itself,
        )],
    ),
    (
        ProvidedMethod::Cmp,
        &[fallback(
            ProvidedMethod::CmpBy,
            Through::Comparing(Comparison::Cmp),
            Answer::Itself,
        )],
    ),
    (
        ProvidedMethod::IsSorted,
        &[fallback(
            ProvidedMethod::IsSortedBy,
            Through::Comparing(Comparison::LessOrEqual),
            Answer::Itself,
        )],
    ),
    (
        ProvidedMethod::MaxByKey,
        &[fallback(
            ProvidedMethod::Map,
            Through::Mapping(Mapped::Keyed),
            Answer::Never,
        )],
    ),
    (
        ProvidedMethod::MinByKey,
        &[fallback(
            ProvidedMethod::Map,
            Through::Mapping(Mapped::Keyed),
            Answer::Never,
        )],
    ),
    (
        ProvidedMethod::IsSortedByKey,
        &[fallback(
            ProvidedMethod::Map,
            Through::Mapping(Mapped::Itself),
            Answer::Never,
        )],
    ),
];

/// What the default of `method` reaches, in the order it reaches them.
pub(super) fn fallbacks(method: ProvidedMethod) -> &'static [Fallback] {
    FALLBACKS
        .iter()
        .find(|(of, _)| *of == method)
        .map_or(&[], |(_, reached)| *reached)
}
