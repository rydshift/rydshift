//! The host proxies of a generic export: each slot's proxy is generic over the function's
//! lifetimes, an associated type the bound leaves free names its slot's proxy, and a method with
//! no receiver is called by its slot's entry.

use super::super::proxies::{proxy_argument, proxy_items, receiver_sugar, types_read};
use super::super::{Exported, exports_module};
use super::home;
use crate::island::classification::crossing::{Access, Crossing, Given, Lend};
use crate::island::classification::homes::Safety;
use crate::island::classification::proxies::{
    Answered, Arguments, Handed, Implemented, Proxies, ProxyImpl, ProxyInput, ProxyMethod,
    ProxyOutput, ProxySlot, Receiver,
};

/// `T: IntoIterator<Item = &'a str>`, whose `IntoIter` is a slot of its own.
fn iterated() -> Proxies {
    let next = ProxyMethod {
        index: 0,
        ordinal: 1,
        name: "next".to_owned(),
        safety: Safety::Safe,
        lifetimes: Vec::new(),
        receiver: Receiver::Taken,
        arguments: Arguments::Separate,
        generics: String::new(),
        where_clause: String::new(),
        island_values: Vec::new(),
        inputs: vec![ProxyInput {
            ty: "&mut __RydshiftProxy1<'__rydshift0>".to_owned(),
            crossing: Handed::Proxy {
                slot: 1,
                access: Access::Mutable,
            },
        }],
        output: ProxyOutput {
            ty: "Option<&'__rydshift0 str>".to_owned(),
            crossing: Answered::Decoded,
            kept: None,
        },
    };
    let into_iter = ProxyMethod {
        index: 1,
        ordinal: 0,
        name: "into_iter".to_owned(),
        safety: Safety::Safe,
        lifetimes: Vec::new(),
        receiver: Receiver::Taken,
        arguments: Arguments::Separate,
        generics: String::new(),
        where_clause: String::new(),
        island_values: Vec::new(),
        inputs: vec![ProxyInput {
            ty: "__RydshiftProxy0<'__rydshift0>".to_owned(),
            crossing: Handed::Proxy {
                slot: 0,
                access: Access::Moved,
            },
        }],
        output: ProxyOutput {
            ty: "__RydshiftProxy1<'__rydshift0>".to_owned(),
            crossing: Answered::Proxy { slot: 1 },
            kept: None,
        },
    };
    Proxies {
        lifetimes: vec!["'__rydshift0".to_owned()],
        slots: vec![
            ProxySlot {
                implementations: vec![ProxyImpl {
                    trait_path: "std::iter::IntoIterator".to_owned(),
                    implemented: Implemented::Proxy,
                    safety: Safety::Safe,
                    associated: vec![
                        ("Item".to_owned(), "&'__rydshift0 str".to_owned()),
                        (
                            "IntoIter".to_owned(),
                            "__RydshiftProxy1<'__rydshift0>".to_owned(),
                        ),
                    ],
                    methods: vec![into_iter],
                }],
            },
            ProxySlot {
                implementations: vec![ProxyImpl {
                    trait_path: "std::iter::Iterator".to_owned(),
                    implemented: Implemented::Proxy,
                    safety: Safety::Safe,
                    associated: vec![("Item".to_owned(), "&'__rydshift0 str".to_owned())],
                    methods: vec![next],
                }],
            },
        ],
        mentions: Vec::new(),
    }
}

#[test]
fn each_proxy_and_its_impls_are_generic_over_the_functions_lifetimes() {
    let written = proxy_items(&iterated());
    for slot in [0, 1] {
        assert!(
            written.contains(&format!(
                "struct __RydshiftProxy{slot}<'__rydshift0>(pub(crate) crate::__rydshift_wire::proxy::Held, pub(crate) crate::__rydshift_extern_core::marker::PhantomData<(&'__rydshift0 (),)>); impl<'__rydshift0> crate::__rydshift_extern_core::ops::Drop for __RydshiftProxy{slot}<'__rydshift0> {{ "
            )),
            "{written}"
        );
    }
    assert!(
        written.contains(
            "impl<'__rydshift0> std::iter::IntoIterator for __RydshiftProxy0<'__rydshift0> { type Item = &'__rydshift0 str; type IntoIter = __RydshiftProxy1<'__rydshift0>; fn into_iter(self: __RydshiftProxy0<'__rydshift0>) -> __RydshiftProxy1<'__rydshift0> { let entry: u64 = self.0.into_entry(); "
        ),
        "{written}"
    );
    assert!(
        written.contains("let value = __RydshiftProxy1(crate::__rydshift_wire::proxy::Held::owned(match crate::__rydshift_wire::Decode::decode(&mut answer) {"),
        "{written}"
    );
    assert!(
        written.contains("}), crate::__rydshift_extern_core::marker::PhantomData);"),
        "{written}"
    );
    assert!(
        written.contains(
            "impl<'__rydshift0> std::iter::Iterator for __RydshiftProxy1<'__rydshift0> { type Item = &'__rydshift0 str; fn next(self: &mut __RydshiftProxy1<'__rydshift0>) -> Option<&'__rydshift0 str> { let entry: u64 = self.0.entry(); "
        ),
        "{written}"
    );
    assert!(
        written.contains(
            "static __RYDSHIFT_TYPES: crate::__rydshift_extern_core::cell::Cell<[u64; 2]>"
        ),
        "{written}"
    );
}

#[test]
fn the_export_hands_the_function_a_proxy_with_its_lifetimes_inferred() {
    let proxies = iterated();
    assert_eq!(
        proxy_argument(&proxies, 0, Access::Moved, "held0"),
        "__RydshiftProxy0(crate::__rydshift_wire::proxy::Held::owned(held0), crate::__rydshift_extern_core::marker::PhantomData)"
    );
    assert_eq!(
        proxy_argument(&proxies, 1, Access::Shared, "held1"),
        "&__RydshiftProxy1(crate::__rydshift_wire::proxy::Held::lent(held1), crate::__rydshift_extern_core::marker::PhantomData)"
    );
    assert!(
        types_read(&proxies).starts_with("let types: [u64; 2] = "),
        "{}",
        types_read(&proxies)
    );
    // A function with no lifetimes has proxies that hold nothing beside the entry.
    let plain = Proxies {
        lifetimes: Vec::new(),
        slots: proxies.slots,
        mentions: Vec::new(),
    };
    assert_eq!(
        proxy_argument(&plain, 0, Access::Mutable, "held0"),
        "&mut __RydshiftProxy0(crate::__rydshift_wire::proxy::Held::lent(held0))"
    );
    assert!(
        proxy_items(&plain).contains("struct __RydshiftProxy0(pub(crate) crate::__rydshift_wire::proxy::Held); impl crate::__rydshift_extern_core::ops::Drop for __RydshiftProxy0 { "),
        "{}",
        proxy_items(&plain)
    );
}

#[test]
fn the_proxies_module_is_named_by_the_function_as_the_export_need_be_no_identifier() {
    let crossing = Crossing::Bytes {
        params: vec![Lend::Proxy {
            slot: 0,
            access: Access::Moved,
        }],
        output: Given::ENCODED,
    };
    let proxies = iterated();
    let written = exports_module(
        &[Exported {
            export: "rydshift:lib:walks:island:4",
            function: "island_4".to_owned(),
            crossing: &crossing,
            home: &home("super::walk", Safety::Safe),
            proxies: &proxies,
        }],
        &[],
    );
    assert!(
        written.contains("pub(crate) mod __rydshift_proxies_island_4 { ")
            && written.contains("use self::__rydshift_proxies_island_4::*; ")
            && written.contains("#[unsafe(export_name = \"rydshift:lib:walks:island:4\")]"),
        "{written}"
    );
}

#[test]
fn a_function_trait_s_receiver_is_written_as_self_is_for_the_rust_call_abi() {
    assert_eq!(receiver_sugar("&'a mut __RydshiftProxy0"), "&'a mut self");
    assert_eq!(
        receiver_sugar("&'a __RydshiftProxy0<'__rydshift0>"),
        "&'a self"
    );
    assert_eq!(receiver_sugar("&mut __RydshiftProxy0"), "&mut self");
    assert_eq!(receiver_sugar("__RydshiftProxy0"), "self");
}

/// `iterated`, as the proxies of the island function of an island value's method whose family
/// names the first slot's type: the other slot's proxy is generic over it.
fn mentioning() -> Proxies {
    Proxies {
        mentions: vec![0],
        ..iterated()
    }
}

#[test]
fn a_proxy_of_an_island_value_method_s_function_is_generic_over_the_slot_types_its_family_names() {
    let written = proxy_items(&mentioning());
    // The mention's own proxy is not generic; every other is, laid out as what it holds.
    assert!(
        written.contains("pub(crate) struct __RydshiftProxy0<'__rydshift0>(pub(crate) crate::__rydshift_wire::proxy::Held, pub(crate) crate::__rydshift_extern_core::marker::PhantomData<(&'__rydshift0 (),)>); "),
        "{written}"
    );
    assert!(
        written.contains(
            "#[repr(transparent)] pub(crate) struct __RydshiftProxy1<'__rydshift0, __RydshiftMention0 = __RydshiftProxy0<'__rydshift0>>(pub(crate) crate::__rydshift_wire::proxy::Held, pub(crate) crate::__rydshift_extern_core::marker::PhantomData<(&'__rydshift0 (), fn() -> __RydshiftMention0,)>); impl<'__rydshift0, __RydshiftMention0> crate::__rydshift_extern_core::ops::Drop for __RydshiftProxy1<'__rydshift0, __RydshiftMention0> { "
        ),
        "{written}"
    );
    // Its impls are generic over the mentions too, each a proxy of the traits its slot implements.
    assert!(
        written.contains(
            "impl<'__rydshift0, __RydshiftMention0: crate::__rydshift_wire::proxy::Proxy + std::iter::IntoIterator> std::iter::Iterator for __RydshiftProxy1<'__rydshift0, __RydshiftMention0> { type Item = &'__rydshift0 str; fn next(self: &mut __RydshiftProxy1<'__rydshift0, __RydshiftMention0>) -> Option<&'__rydshift0 str> { "
        ),
        "{written}"
    );
    // The mention's proxy names the other at its default, which is the mention's own.
    assert!(
        written.contains("type IntoIter = __RydshiftProxy1<'__rydshift0>; fn into_iter(self: __RydshiftProxy0<'__rydshift0>) -> __RydshiftProxy1<'__rydshift0> { "),
        "{written}"
    );
}

#[test]
fn a_generic_proxy_reaches_a_mention_s_value_through_the_proxy_trait() {
    // `iterated`'s `next` answers the mention's proxy instead of text, which a proxy generic over
    // the mention makes as the mention's type does.
    let mut proxies = mentioning();
    if let Some(next) = proxies
        .slots
        .get_mut(1)
        .and_then(|slot| slot.implementations.first_mut())
        .and_then(|implementation| implementation.methods.first_mut())
    {
        next.output = ProxyOutput {
            ty: "__RydshiftProxy0<'__rydshift0>".to_owned(),
            crossing: Answered::Proxy { slot: 0 },
            kept: None,
        };
    }
    let written = proxy_items(&proxies);
    assert!(written.contains("-> __RydshiftMention0 { "), "{written}");
    assert!(
        written.contains("<__RydshiftMention0 as crate::__rydshift_wire::proxy::Proxy>::of(crate::__rydshift_wire::proxy::Held::owned("),
        "{written}"
    );
}

#[test]
fn a_value_the_island_keeps_is_shown_to_the_program_where_lent_and_given_where_moved() {
    let input = |ty: &str, access| ProxyInput {
        ty: ty.to_owned(),
        crossing: Handed::Kept { access },
    };
    let show = ProxyMethod {
        index: 0,
        ordinal: 0,
        name: "show".to_owned(),
        safety: Safety::Safe,
        lifetimes: Vec::new(),
        receiver: Receiver::None,
        arguments: Arguments::Separate,
        generics: String::new(),
        where_clause: String::new(),
        island_values: Vec::new(),
        inputs: vec![
            input("&super::Failure<__RydshiftProxy0>", Access::Shared),
            input("super::Failure<__RydshiftProxy0>", Access::Moved),
        ],
        output: ProxyOutput {
            ty: "String".to_owned(),
            crossing: Answered::Decoded,
            kept: None,
        },
    };
    let proxies = Proxies {
        lifetimes: Vec::new(),
        slots: vec![ProxySlot {
            implementations: vec![ProxyImpl {
                trait_path: "super::Style".to_owned(),
                implemented: Implemented::Proxy,
                safety: Safety::Safe,
                associated: Vec::new(),
                methods: vec![show],
            }],
        }],
        mentions: Vec::new(),
    };
    let written = proxy_items(&proxies);
    for placed in ["show(&*", "give("] {
        assert!(
            written.contains(&format!(
                "= crate::__rydshift_wire::Encode::encode(&crate::__rydshift_wire::handle::{placed}"
            )),
            "{placed} in {written}"
        );
    }
}
