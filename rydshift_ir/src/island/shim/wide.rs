//! The island's half of the codec of a value it keeps whose size only a pointer to it knows: in a
//! value of another type it is behind a reference or a box, each crossing as where it is kept.

use super::super::classification::records::Record;
use super::bridged::homes_left;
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
    let read_boxed = format!(
        "{placed} let leaving = {from}::homes::Leaving::begin(); let value = unsafe {{ {from}::handle::read_boxed(placed, &{from}::Input::continued(&[], input.handed())) }}; {} {result}::Ok(value)",
        match homes_left((to, from)) {
            moved if moved.is_empty() => "let _ = leaving;".to_owned(),
            moved => moved,
        }
    );
    let lend = |output: &str, read: &str| {
        format!(
            "impl{declared} {to}::lend::Lent<'held> for {output}{required} {{ fn lend(input: &mut {to}::Input<'_>, _held: &'held {to}::lend::Held) -> {result}<Self, {to}::Malformed> {{ {read} }} }} "
        )
    };
    let borrow = |borrow: &str| {
        format!("{placed} {result}::Ok(unsafe {{ {from}::handle::{borrow}(placed) }})")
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
        lend(&format!("&'held {named}"), &borrow("borrow_placed")),
        lend(&format!("&'held mut {named}"), &borrow("borrow_placed_mut")),
        lend(&format!("{boxed}<{named}>"), &read_boxed),
        format!(
            "impl{declared} {to}::Encode for {named}{required} {{ fn encode(&self, {written} {{ {} }} }} ",
            write("show")
        ),
        format!(
            "impl{declared} {to}::Give for {boxed}<{named}>{required} {{ fn give(self, {written} {{ {} }} }} ",
            write("give_boxed")
        ),
        format!(
            "impl{declared} {to}::Decode for {boxed}<{named}>{required} {{ fn decode(input: &mut {to}::Input<'_>) -> {result}<Self, {to}::Malformed> {{ {read_boxed} }} }} "
        ),
        format!(
            "impl{declared} {to}::Forget for {boxed}<{named}>{required} {{ fn forget(self) {{ crate::__rydshift_extern_core::mem::forget(self) }} }} "
        ),
        held(record, (to, from)),
    ]
    .concat()
}

/// How an `Rc` or an `Arc` of a value of `record` crosses: the box the island keeps it in, by the
/// handles of the codec `from`, is the allocation, and a weak reference to one dropped before the
/// island saw it is made of the metadata the program held its pointer with.
fn held(record: &Record, (to, from): (&str, &str)) -> String {
    let result = "crate::__rydshift_extern_core::result::Result";
    let option = "crate::__rydshift_extern_core::option::Option";
    let boxed = "crate::__rydshift_extern_std::boxed::Box";
    let (declared, named, required) = held_generics(record, record.lifetimes(), "");
    let pointed: String = [("rc", "Rc", "rc"), ("sync", "Arc", "arc")]
        .iter()
        .map(|(module, pointer, new)| {
            let pointer = format!("crate::__rydshift_extern_std::{module}::{pointer}");
            let weak = format!("crate::__rydshift_extern_std::{module}::Weak");
            format!(
                "fn {new}(read: {boxed}<Self>) -> {pointer}<Self> {{ {pointer}::from(read) }} \
                 fn reserve_{new}(input: &{to}::Input<'_>) -> {option}<*const Self> {{ <Self as {to}::held::Held>::kept(input) }} \
                 unsafe fn fill_{new}(at: *const Self, read: {boxed}<Self>) -> {pointer}<Self> {{ {to}::held::wide::forget_box(read); unsafe {{ {pointer}::from_raw(at) }} }} \
                 fn let_go_{new}(held: {pointer}<Self>, parted: {to}::held::Parted<'_>) -> {result}<bool, {to}::TooLong> {{ {to}::held::wide::let_go_{new}(held, parted) }} \
                 fn dead_{new}(extent: usize) -> {weak}<Self> {{ {to}::held::wide::dead_{new}::<Self>(extent) }} "
            )
        })
        .collect();
    let dangling: String = ["rc", "sync"]
        .iter()
        .map(|module| {
            format!(
                "impl{declared} {to}::shared::weak::{module}::Dangling for crate::__rydshift_extern_std::{module}::Weak<{named}>{required} {{ fn dangling() -> {option}<Self> {{ {option}::None }} }} "
            )
        })
        .collect();
    format!(
        "impl{declared} {to}::held::Held for {named}{required} {{ type Read = {boxed}<Self>; \
         fn read(input: &mut {to}::Input<'_>) -> {result}<{boxed}<Self>, {to}::Malformed> {{ <{boxed}<Self> as {to}::Decode>::decode(input) }} \
         fn kept(input: &{to}::Input<'_>) -> {option}<*const Self> {{ {from}::held::wide::kept::<Self>(&{from}::Input::continued(input.rest(), input.handed())) }} \
         fn skip_kept(input: &mut {to}::Input<'_>) -> {result}<(), {to}::Malformed> {{ {to}::held::wide::skip_kept::<Self>(input) }} \
         fn dropped_extent(input: &mut {to}::Input<'_>) -> {result}<usize, {to}::Malformed> {{ <usize as {to}::Decode>::decode(input) }} \
         fn write(&self, output: &mut crate::__rydshift_extern_std::vec::Vec<u8>) -> {result}<(), {to}::TooLong> {{ {to}::Encode::encode(self, output) }} \
         fn place(&self, numbers: crate::__rydshift_extern_std::vec::Vec<u64>) {{ crate::__rydshift_extern_core::mem::drop(numbers) }} \
         {pointed}}} {dangling}"
    )
}
