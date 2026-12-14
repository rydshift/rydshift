//! The island's half of the codec of a value it keeps whose size only a pointer to it knows: in a
//! value of another type it is behind a reference or a box, each crossing as where it is kept.

use super::super::classification::records::Record;
use super::lent::held_generics;

/// How the codec `to` writes a reference to or a box of a value of `record` inside a value of
/// another type, and reads each back, by the handles of the codec `from`.
pub(super) fn wide_codec(record: &Record, (to, from): (&str, &str)) -> String {
    let result = "crate::__rydshift_extern_core::result::Result";
    let boxed = "crate::__rydshift_extern_std::boxed::Box";
    let (declared, named, required) = held_generics(record, record.lifetimes(), "");
    let placed = format!(
        "let address = <usize as {to}::Decode>::decode(input)?; let extent = <usize as {to}::Decode>::decode(input)?; let placed = unsafe {{ {from}::handle::Placed::of_words(address, extent) }};"
    );
    let lend = |output: &str, borrow: &str| {
        format!(
            "impl{declared} {to}::lend::Lent<'held> for {output}{required} {{ fn lend(input: &mut {to}::Input<'_>, _held: &'held {to}::lend::Held) -> {result}<Self, {to}::Malformed> {{ {placed} {result}::Ok(unsafe {{ {from}::handle::{borrow}(placed) }}) }} }} "
        )
    };
    let written = format!(
        "output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> {result}<(), {to}::TooLong>"
    );
    let write = |placed: &str| {
        format!(
            "{from}::Encode::encode(&{from}::handle::{placed}(self), output).map_err(|too_long| {to}::TooLong(too_long.0))"
        )
    };
    [
        lend(&format!("&'held {named}"), "borrow_placed"),
        lend(&format!("&'held mut {named}"), "borrow_placed_mut"),
        lend(&format!("{boxed}<{named}>"), "take_boxed"),
        format!(
            "impl{declared} {to}::Encode for {named}{required} {{ fn encode(&self, {written} {{ {} }} }} ",
            write("show")
        ),
        format!(
            "impl{declared} {to}::Give for {boxed}<{named}>{required} {{ fn give(self, {written} {{ {} }} }} ",
            write("give_boxed")
        ),
        format!(
            "impl{declared} {to}::Decode for {boxed}<{named}>{required} {{ fn decode(input: &mut {to}::Input<'_>) -> {result}<Self, {to}::Malformed> {{ {placed} {result}::Ok(unsafe {{ {from}::handle::take_boxed(placed) }}) }} }} "
        ),
        format!(
            "impl{declared} {to}::Forget for {boxed}<{named}>{required} {{ fn forget(self) {{ crate::__rydshift_extern_core::mem::forget(self) }} }} "
        ),
    ]
    .concat()
}
