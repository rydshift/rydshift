//! What an export writes of what an island function gave back, as its crossing says.

use super::super::classification::crossing::Given;
use super::WIRE_MODULE;

/// The statements that write `value`, which is what a function gave back or a part of it,
/// to `output` as `given` says. `depth` keeps the names of the parts of one apart.
pub(super) fn give(given: &Given, value: &str, output: &str, depth: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let encode = |what: &str| format!("{wire}::Encode::encode(&{what}, {output})?; ");
    // What the function gave back is moved into what is written: an error's payload stays in
    // the island.
    let given_value = |what: &str| format!("{wire}::Give::give({what}, {output})?; ");
    // A value of either side of an option or a result, after the byte that says which.
    let side = |path: &str, tag: u8, inner: Option<&Given>| {
        let part = format!("given{depth}");
        match inner {
            Some(inner) => format!(
                "{path}({part}) => {{ {}{}}} ",
                encode(&format!("{tag}_u8")),
                // As deep as the type nests, far short of the most a `usize` counts.
                give(inner, &part, output, depth.saturating_add(1))
            ),
            None => format!("{path} => {{ {}}} ", encode(&format!("{tag}_u8"))),
        }
    };
    match given {
        Given::Encoded => given_value(value),
        Given::ShownError => encode(&format!("{wire}::error::show({value})")),
        Given::Handle => encode(&format!("{wire}::handle::give({value})")),
        Given::Shown => encode(&format!("{wire}::handle::show({value})")),
        Given::ShownElements => encode(&format!("{wire}::handle::show_elements({value})")),
        Given::Option(inner) => format!(
            "match {value} {{ {}{}}} ",
            side(
                "crate::__rydshift_extern_core::option::Option::None",
                0,
                None
            ),
            side(
                "crate::__rydshift_extern_core::option::Option::Some",
                1,
                Some(inner)
            )
        ),
        Given::Result(success, failure) => format!(
            "match {value} {{ {}{}}} ",
            side(
                "crate::__rydshift_extern_core::result::Result::Ok",
                0,
                Some(success)
            ),
            side(
                "crate::__rydshift_extern_core::result::Result::Err",
                1,
                Some(failure)
            )
        ),
        Given::ControlFlow(broken, continued) => format!(
            "match {value} {{ {}{}}} ",
            side(
                "crate::__rydshift_extern_core::ops::ControlFlow::Continue",
                0,
                Some(continued)
            ),
            side(
                "crate::__rydshift_extern_core::ops::ControlFlow::Break",
                1,
                Some(broken)
            )
        ),
        Given::Tuple(fields) => {
            let names = (0..fields.len())
                .map(|index| format!("given{depth}_{index}"))
                .collect::<Vec<_>>();
            let written = fields
                .iter()
                .zip(&names)
                .map(|(field, name)| give(field, name, output, depth.saturating_add(1)))
                .collect::<String>();
            format!("{{ let ({},) = {value}; {written}}} ", names.join(", "))
        }
        Given::Vec(inner) => format!(
            "{wire}::give_vec({value}, {output}, |given{depth}, written{depth}| {{ {}crate::__rydshift_extern_core::result::Result::Ok(()) }})?; ",
            give(
                inner,
                &format!("given{depth}"),
                &format!("written{depth}"),
                depth.saturating_add(1)
            )
        ),
        // A boxed value the island keeps stays in its box, which may hold what only a pointer
        // knows the size of.
        Given::Box(inner) if **inner == Given::Handle => {
            encode(&format!("{wire}::handle::give_boxed({value})"))
        }
        Given::Box(inner) => format!(
            "{{ let given{depth} = *{value}; {}}} ",
            give(
                inner,
                &format!("given{depth}"),
                output,
                depth.saturating_add(1)
            )
        ),
        Given::Array(inner) => format!(
            "for given{depth} in {value} {{ {}}} ",
            give(
                inner,
                &format!("given{depth}"),
                output,
                depth.saturating_add(1)
            )
        ),
        // The program takes back the value the proxy holds by its entry.
        Given::Proxy { .. } => encode(&format!("{value}.0.into_entry()")),
    }
}
