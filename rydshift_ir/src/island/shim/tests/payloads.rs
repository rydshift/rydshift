//! The payloads of `io::Error` that cross as their values: each type's functions beside its
//! codec, exported by names its identity makes, and the crate's table, which declares them.

use super::super::{Declaring, payload_module, payloads_module};
use super::record;
use crate::call::TypeIdentity;
use crate::island::classification::records::{Fields, RecordShape};

#[test]
fn a_payloads_functions_are_exported_by_its_identity_beside_its_codec() {
    let loud = record("Loud", RecordShape::Struct(Fields::Tuple(1)));
    let written = payload_module(&loud, TypeIdentity(0xab), &Declaring::named());
    let name = "__rydshift_payload_000000000000000000000000000000ab";
    assert!(written.starts_with(&format!("mod {name} {{ ")), "{written}");
    for function in ["is", "decode", "give", "forget"] {
        assert!(
            written.contains(&format!(
                "#[unsafe(export_name = \"{name}_{function}\")] fn {function}("
            )),
            "{written}"
        );
    }
    assert!(written.contains("payload.is::<super::Loud>()"), "{written}");
    assert!(
        written.contains("payload.downcast::<super::Loud>().map(|value| crate::__rydshift_wire::Give::give(*value, output))"),
        "{written}"
    );
}

#[test]
fn the_table_declares_each_payloads_functions_by_the_names_they_are_exported_by() {
    assert_eq!(
        payloads_module(&[]),
        "#[doc(hidden)] pub mod __rydshift_payloads { pub static PAYLOADS: &[crate::__rydshift_wire::payload::Payload] = &[]; }"
    );
    let written = payloads_module(&[TypeIdentity(1), TypeIdentity(2)]);
    assert!(written.contains("unsafe extern \"Rust\" { "), "{written}");
    for (index, identity) in [
        (0, "00000000000000000000000000000001"),
        (1, "00000000000000000000000000000002"),
    ] {
        assert!(
            written.contains(&format!(
                "#[link_name = \"__rydshift_payload_{identity}_decode\"] safe fn decode{index}("
            )),
            "{written}"
        );
        assert!(
            written.contains(&format!(
                "crate::__rydshift_wire::payload::Payload {{ identity: \"{identity}\", is: is{index}, decode: decode{index}, give: give{index}, forget: forget{index} }}, "
            )),
            "{written}"
        );
    }
}
