//! How the island keeps what a proxy's answer borrows, for as long as it borrows.

use super::super::super::classification::proxies::{Kept, Lasting};
use super::super::WIRE_MODULE;

/// The part of an answer `kept` describes, read from `input`, a mutable reference to what is
/// left of it: what it borrows kept for as long as it may live, and lent from there. `depth` keeps
/// the names of the readers inside one apart.
pub(super) fn read(kept: &Kept, input: &str, depth: usize) -> String {
    let wire = format!("crate::{WIRE_MODULE}");
    let decoded = format!("{wire}::Decode::decode({input})?");
    let reader = |inner: &Kept| {
        let inner_input = format!("input{depth}");
        format!(
            "|{inner_input}| crate::__rydshift_extern_core::result::Result::Ok({})",
            // As deep as the type nests, far short of the most a `usize` counts.
            read(inner, &inner_input, depth.saturating_add(1))
        )
    };
    match kept {
        Kept::Owned { ty } => format!("<{ty} as {wire}::Decode>::decode({input})?"),
        // The function's lifetimes lie within the export's call, which keeps it.
        Kept::Lent {
            lasting: Lasting::Call,
        } => format!(
            "{wire}::lend::Lent::lend({input}, unsafe {{ {wire}::kept::keep({wire}::lend::Held::new()) }})?"
        ),
        Kept::Lent {
            lasting: Lasting::Run,
        } => format!("{wire}::lend::Lent::lend({input}, {wire}::lend::Held::for_the_run())?"),
        // The program holds the handle for as long as it lends the value.
        Kept::Handle => format!("unsafe {{ {wire}::handle::borrow_placed({decoded}) }}"),
        // The program's error is lent for the export's call, which keeps the island's hold of it.
        Kept::Error => format!("unsafe {{ {wire}::error::shown({decoded}) }}?"),
        Kept::IslandValue { table, ty } => {
            format!("{wire}::island_values::take::<{table}, {ty}>({decoded})?")
        }
        Kept::Option(inner) => {
            format!("{wire}::parts::take_option({input}, {})?", reader(inner))
        }
        Kept::Result(value, error) => format!(
            "{wire}::parts::take_result({input}, {}, {})?",
            reader(value),
            reader(error)
        ),
        Kept::Tuple(parts) => {
            let read: String = parts
                .iter()
                .map(|part| format!("{}, ", read(part, input, depth)))
                .collect();
            format!("({read})")
        }
        Kept::Vec(element) => {
            format!("{wire}::parts::take_vec({input}, {})?", reader(element))
        }
        Kept::Slice(element) => {
            format!("{wire}::parts::take_slice({input}, {})?", reader(element))
        }
    }
}
