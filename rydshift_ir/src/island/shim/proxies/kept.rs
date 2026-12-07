//! How the island keeps what a proxy's answer borrows, for as long as it borrows.

use super::super::super::classification::proxies::{Kept, Lasting};
use super::super::WIRE_MODULE;

/// The type the island reads a part of an answer that borrows into.
pub(super) fn holder(kept: &Kept) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    match kept {
        Kept::Owned { ty } => ty.clone(),
        Kept::Lent { ty, .. } => format!("<{ty} as {wire}::lend::Lent<'static>>::Held"),
        Kept::Handle => format!("{wire}::handle::Placed<_>"),
        Kept::Error => format!("{wire}::error::Shown"),
        Kept::IslandValue { .. } => "u64".to_owned(),
        Kept::Option(inner) => format!(
            "crate::__rydshift_extern_core::option::Option<{}>",
            holder(inner)
        ),
        Kept::Result(value, error) => format!(
            "crate::__rydshift_extern_core::result::Result<{}, {}>",
            holder(value),
            holder(error)
        ),
        Kept::Tuple(parts) => {
            let held: Vec<String> = parts
                .iter()
                .map(|part| format!("{}, ", holder(part)))
                .collect();
            format!("({})", held.concat())
        }
        Kept::Vec(element) => format!(
            "crate::__rydshift_extern_std::vec::Vec<{}>",
            holder(element)
        ),
    }
}

/// The part of an answer `kept` describes, made of `value`, what the island read for it: what
/// it borrows kept for as long as it may live, and lent from there.
pub(super) fn lent(kept: &Kept, value: &str) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    match kept {
        Kept::Owned { .. } => value.to_owned(),
        // The function's lifetimes lie within the export's call, which keeps it.
        Kept::Lent {
            lasting: Lasting::Call,
            ..
        } => format!("{wire}::lend::Lent::lend(unsafe {{ {wire}::kept::keep({value}) }})?"),
        Kept::Lent {
            lasting: Lasting::Run,
            ..
        } => format!(
            "{wire}::lend::Lent::lend(crate::__rydshift_extern_std::boxed::Box::leak(crate::__rydshift_extern_std::boxed::Box::new({value})))?"
        ),
        // The program holds the handle for as long as it lends the value.
        Kept::Handle => format!("unsafe {{ {wire}::handle::borrow_placed({value}) }}"),
        // The program's error is lent for the export's call, which keeps the island's hold of it.
        Kept::Error => format!("unsafe {{ {wire}::error::shown({value}) }}?"),
        Kept::IslandValue { table, ty } => {
            format!("{wire}::island_values::take::<{table}, {ty}>({value})?")
        }
        Kept::Option(inner) => format!(
            "match {value} {{ crate::__rydshift_extern_core::option::Option::Some(value) => crate::__rydshift_extern_core::option::Option::Some({}), crate::__rydshift_extern_core::option::Option::None => crate::__rydshift_extern_core::option::Option::None }}",
            lent(inner, "value")
        ),
        Kept::Result(ok, error) => format!(
            "match {value} {{ crate::__rydshift_extern_core::result::Result::Ok(value) => crate::__rydshift_extern_core::result::Result::Ok({}), crate::__rydshift_extern_core::result::Result::Err(value) => crate::__rydshift_extern_core::result::Result::Err({}) }}",
            lent(ok, "value"),
            lent(error, "value")
        ),
        Kept::Tuple(parts) => {
            let names: Vec<String> = (0..parts.len())
                .map(|index| format!("part{index}, "))
                .collect();
            let made: Vec<String> = parts
                .iter()
                .enumerate()
                .map(|(index, part)| format!("{}, ", lent(part, &format!("part{index}"))))
                .collect();
            format!(
                "{{ let ({}) = {value}; ({}) }}",
                names.concat(),
                made.concat()
            )
        }
        Kept::Vec(element) => format!(
            "{value}.into_iter().map(|value| crate::__rydshift_extern_core::result::Result::Ok::<_, {wire}::Malformed>({})).collect::<crate::__rydshift_extern_core::result::Result<crate::__rydshift_extern_std::vec::Vec<_>, _>>()?",
            lent(element, "value")
        ),
    }
}
