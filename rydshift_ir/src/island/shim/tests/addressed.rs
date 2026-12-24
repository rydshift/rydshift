//! What a proxy's method is handed of a value that holds text or a run, moved or copied to a
//! program that reads addresses: it is written inside `lent_where::addressed`.

use super::super::proxies::proxy_items;
use crate::island::classification::crossing::Access;
use crate::island::classification::homes::Safety;
use crate::island::classification::proxies::{
    Answered, Arguments, Handed, Implemented, Proxies, ProxyImpl, ProxyInput, ProxyMethod,
    ProxyOutput, ProxySlot, Receiver,
};

/// `T: Sees`, whose `see` is handed a pair moved and a pair copied.
fn seeing() -> Proxies {
    let input = |ty: &str, crossing| ProxyInput {
        ty: ty.to_owned(),
        crossing,
        kept: None,
    };
    let see = ProxyMethod {
        index: 0,
        ordinal: 0,
        name: "see".to_owned(),
        safety: Safety::Safe,
        lifetimes: Vec::new(),
        receiver: Receiver::Taken,
        arguments: Arguments::Separate,
        generics: String::new(),
        where_clause: String::new(),
        island_values: Vec::new(),
        inputs: vec![
            input(
                "&mut __RydshiftProxy0",
                Handed::Proxy {
                    slot: 0,
                    access: Access::Mutable,
                },
            ),
            input(
                "(String, u8)",
                Handed::Addressed {
                    access: Access::Moved,
                },
            ),
            input(
                "(&str, u8)",
                Handed::Addressed {
                    access: Access::Copied,
                },
            ),
        ],
        output: ProxyOutput {
            ty: "()".to_owned(),
            crossing: Answered::Decoded,
            kept: None,
        },
    };
    Proxies {
        lifetimes: Vec::new(),
        slots: vec![ProxySlot {
            copied: false,
            implementations: vec![ProxyImpl {
                trait_path: "crate::Sees".to_owned(),
                implemented: Implemented::Proxy,
                safety: Safety::Safe,
                associated: Vec::new(),
                methods: vec![see],
            }],
        }],
        mentions: Vec::new(),
        visibility: "pub(crate)".to_owned(),
    }
}

#[test]
fn what_is_moved_or_copied_is_written_where_it_lies() {
    let written = proxy_items(&seeing());
    for write in [
        "crate::__rydshift_wire::Give::give(argument1, &mut input)",
        "crate::__rydshift_wire::Encode::encode(&argument2, &mut input)",
    ] {
        assert!(
            written.contains(&format!(
                "= crate::__rydshift_wire::lent_where::addressed(|| {write})"
            )),
            "{write} in {written}"
        );
    }
}
