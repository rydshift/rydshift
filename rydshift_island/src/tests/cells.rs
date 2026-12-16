//! Cells the program lends, reached by number, and what goes home of them.

use std::cell::{Cell, RefCell};
use std::{string::String, vec::Vec};

use super::allocations::unplaced_text;
use super::wire::{decoded, encoded};
use crate::wire::cells::{answer_cell, answer_news};
use crate::wire::lend::{Held, Homes, Lent};
use crate::wire::{Encode, Fault, Give, Input, Malformed};

pub fn bytes(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

pub fn of<Value: Encode + ?Sized>(value: &Value) -> Vec<u8> {
    encoded(value).unwrap_or_default()
}

/// A cell the program lends for the first time, under `number`.
pub fn lent_cell(number: u64, held: &[u8]) -> Vec<u8> {
    bytes(&[&number.to_le_bytes(), &[1], held])
}

/// One lent again while it is.
fn lent_again(number: u64) -> Vec<u8> {
    bytes(&[&number.to_le_bytes(), &[0]])
}

pub fn act(number: u64, act: u8, value: &[u8]) -> Result<Vec<u8>, Fault> {
    let mut output = Vec::new();
    answer_cell(&bytes(&[&number.to_le_bytes(), &[act], value]), &mut output)?;
    Ok(output)
}

pub fn news() -> Result<Vec<u8>, Fault> {
    let mut output = Vec::new();
    answer_news(&[], &mut output)?;
    Ok(output)
}

#[test]
fn a_lent_cell_is_one_for_both_sides_and_its_value_goes_home() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(11, &of(&7_u32));
    let cell: &Cell<u32> = Lent::lend(&mut Input::new(&input), &held)?;
    assert_eq!(cell.get(), 7);
    cell.set(8);
    assert_eq!(act(11, 0, &[])?, bytes(&[&[1], &of(&8_u32)]));
    assert_eq!(act(11, 1, &of(&9_u32))?, [1]);
    assert_eq!(cell.get(), 9);
    assert!(news()?.is_empty());
    drop(held);
    assert_eq!(news()?, bytes(&[&11_u64.to_le_bytes(), &of(&9_u32)]));
    // The loan is over, so the number names nothing.
    assert_eq!(act(11, 0, &[])?, [0]);
    Ok(())
}

#[test]
fn a_cell_going_home_after_the_one_it_refers_to_writes_it_by_its_number() -> Result<(), Fault> {
    let held = Held::new();
    let inner = lent_cell(48, &bytes(&[&0_i32.to_le_bytes(), &[7]]));
    let outer = lent_cell(47, &bytes(&[&0_i32.to_le_bytes(), &[1], &inner]));
    let _cell: &RefCell<Option<&RefCell<u8>>> = Lent::lend(&mut Input::new(&outer), &held)?;
    drop(held);
    let expected = bytes(&[
        &48_u64.to_le_bytes(),
        &[0, 1, 7],
        &47_u64.to_le_bytes(),
        &[0, 1, 1],
        &48_u64.to_le_bytes(),
    ]);
    assert_eq!(news()?, expected);
    Ok(())
}

#[test]
fn a_cell_holding_what_another_parameter_lent_goes_home_before_either_is_let_go_of()
-> Result<(), Fault> {
    let (first, second) = (Held::new(), Held::new());
    let input = lent_cell(17, &unplaced_text("first"));
    let cell: &Cell<&str> = Lent::lend(&mut Input::new(&input), &first)?;
    let input = unplaced_text("second");
    let text: &str = Lent::lend(&mut Input::new(&input), &second)?;
    assert_eq!(cell.replace(text), "first");
    drop(Homes([&first, &second]));
    assert_eq!(news()?, bytes(&[&17_u64.to_le_bytes(), &of("second")]));
    drop(second);
    drop(first);
    assert!(news()?.is_empty());
    Ok(())
}

#[test]
fn a_cell_lent_twice_and_one_within_what_is_lent_are_the_same_cell() -> Result<(), Fault> {
    let held = Held::new();
    let pair = bytes(&[&lent_cell(21, &of(&1_u8)), &lent_cell(22, &of(&2_u8))]);
    let both: &(Cell<u8>, Cell<u8>) = Lent::lend(&mut Input::new(&pair), &held)?;
    let second: &Cell<u8> = Lent::lend(&mut Input::new(&lent_again(22)), &held)?;
    assert!(std::ptr::eq(second, &both.1));
    let again = bytes(&[&lent_again(21), &lent_again(22)]);
    let again: &(Cell<u8>, Cell<u8>) = Lent::lend(&mut Input::new(&again), &held)?;
    assert!(std::ptr::eq(again, both));
    second.set(5);
    drop(held);
    let expected = bytes(&[&21_u64.to_le_bytes(), &[1], &22_u64.to_le_bytes(), &[5]]);
    assert_eq!(news()?, expected);
    Ok(())
}

#[test]
fn elements_lent_again_are_those_of_the_slice_lent_first() -> Result<(), Fault> {
    let held = Held::new();
    let option = |cell: Option<Vec<u8>>| match cell {
        Some(cell) => bytes(&[&[1], &cell]),
        None => Vec::from([0]),
    };
    let whole = bytes(&[
        &3_u32.to_le_bytes(),
        &option(Some(lent_cell(31, &of(&1_u16)))),
        &option(None),
        &option(Some(lent_cell(32, &of(&2_u16)))),
    ]);
    let whole: &[Option<Cell<u16>>] = Lent::lend(&mut Input::new(&whole), &held)?;
    let tail = bytes(&[
        &2_u32.to_le_bytes(),
        &option(None),
        &option(Some(lent_again(32))),
    ]);
    let tail: &[Option<Cell<u16>>] = Lent::lend(&mut Input::new(&tail), &held)?;
    assert!(std::ptr::eq(tail, whole.get(1..).unwrap_or_default()));
    drop(held);
    news()?;
    Ok(())
}

#[test]
fn a_cell_lent_alone_before_what_holds_it_is_malformed() {
    let held = Held::new();
    let alone = lent_cell(41, &of(&1_u8));
    assert!(<&Cell<u8>>::lend(&mut Input::new(&alone), &held).is_ok());
    let pair = bytes(&[&lent_again(41), &of(&2_u8)]);
    assert_eq!(
        <&(Cell<u8>, u8)>::lend(&mut Input::new(&pair), &held).err(),
        Some(Malformed::Cell)
    );
    drop(held);
    assert!(news().is_ok());
}

#[test]
fn the_borrows_of_a_lent_ref_cell_are_counted_on_both_sides() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(
        51,
        &bytes(&[&0_i32.to_le_bytes(), &of(&String::from("held"))]),
    );
    let cell: &RefCell<String> = Lent::lend(&mut Input::new(&input), &held)?;
    let guard = cell.borrow_mut();
    assert_eq!(act(51, 3, &[])?, [1, 0]);
    assert_eq!(act(51, 6, &[])?, [1, 0]);
    drop(guard);
    let shown = act(51, 3, &[])?;
    assert_eq!(shown.get(..2), Some([1, 1].as_slice()));
    assert!(cell.try_borrow_mut().is_err());
    act(51, 4, &[])?;
    act(51, 5, &[])?;
    assert!(cell.try_borrow_mut().is_err());
    act(51, 5, &[])?;
    assert!(cell.try_borrow_mut().is_ok());
    assert_eq!(act(51, 6, &[])?.get(..2), Some([1, 1].as_slice()));
    assert!(cell.try_borrow().is_err());
    act(51, 7, &of(&String::from("put back")))?;
    assert_eq!(cell.borrow().as_str(), "put back");
    drop(held);
    let expected = bytes(&[
        &51_u64.to_le_bytes(),
        &[0, 1],
        &of(&String::from("put back")),
    ]);
    assert_eq!(news()?, expected);
    Ok(())
}

#[test]
fn a_borrow_the_program_goes_on_holding_keeps_what_it_took() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(
        71,
        &bytes(&[&0_i32.to_le_bytes(), &of(&String::from("taken"))]),
    );
    let _cell: &RefCell<String> = Lent::lend(&mut Input::new(&input), &held)?;
    assert_eq!(act(71, 6, &[])?.get(..2), Some([1, 1].as_slice()));
    drop(held);
    assert_eq!(news()?, bytes(&[&71_u64.to_le_bytes(), &[0, 0]]));
    Ok(())
}

#[test]
fn a_cell_lent_while_it_is_borrowed_is_borrowed_here_until_the_program_lets_go() -> Result<(), Fault>
{
    let held = Held::new();
    let count = |borrows: i32, value: &[u8]| bytes(&[&borrows.to_le_bytes(), value]);
    let twice = lent_cell(81, &count(2, &of(&7_u8)));
    let cell: &RefCell<u8> = Lent::lend(&mut Input::new(&twice), &held)?;
    assert!(cell.try_borrow_mut().is_err());
    act(81, 5, &[])?;
    assert!(cell.try_borrow_mut().is_err());
    act(81, 5, &[])?;
    act(81, 8, &[])?;
    *cell.borrow_mut() = 8;
    // One whose value the program took out to change holds nothing until it is put back.
    let taken = lent_cell(82, &count(-1, &[]));
    let cell: &RefCell<String> = Lent::lend(&mut Input::new(&taken), &held)?;
    assert!(cell.try_borrow().is_err());
    act(82, 7, &of(&String::from("changed")))?;
    assert_eq!(cell.borrow().as_str(), "changed");
    let still = lent_cell(83, &count(-1, &[]));
    let cell: &RefCell<String> = Lent::lend(&mut Input::new(&still), &held)?;
    assert!(cell.try_borrow().is_err());
    drop(held);
    let expected = bytes(&[
        &81_u64.to_le_bytes(),
        &[0, 1, 8],
        &82_u64.to_le_bytes(),
        &[0, 1],
        &of(&String::from("changed")),
        &83_u64.to_le_bytes(),
        &[0, 0],
    ]);
    assert_eq!(news()?, expected);
    Ok(())
}

#[test]
fn a_cell_that_moves_crosses_as_what_it_holds_and_how_it_is_borrowed() -> Result<(), Malformed> {
    let cell: Cell<u8> = decoded(&bytes(&[&0_u64.to_le_bytes(), &[3]]))?;
    assert_eq!(cell.get(), 3);
    assert_eq!(of(&cell), bytes(&[&0_u64.to_le_bytes(), &[3]]));
    for (state, shared, mutable) in [(0_i8, true, true), (1, true, false), (-1, false, false)] {
        let written = bytes(&[&0_u64.to_le_bytes(), &of(&state), &[4]]);
        let cell: RefCell<u8> = decoded(&written)?;
        assert_eq!(cell.try_borrow().is_ok(), shared);
        assert_eq!(cell.try_borrow_mut().is_ok(), mutable);
        let mut output = Vec::new();
        assert_eq!(cell.give(&mut output), Ok(()));
        assert_eq!(output, written);
    }
    Ok(())
}

#[test]
fn a_reference_a_cell_holds_is_kept_once_for_the_value_it_refers_to() -> Result<(), Malformed> {
    let held = |value: &[u8]| bytes(&[&0_u64.to_le_bytes(), &[1], value]);
    let pair = held(&of(&(3_u8, String::from("kept"))));
    let first: Cell<Option<&(u8, String)>> = decoded(&pair)?;
    let again: Cell<Option<&(u8, String)>> = decoded(&pair)?;
    let same = first
        .get()
        .zip(again.get())
        .is_some_and(|(first, again)| std::ptr::eq(first, again) && first.0 == 3);
    assert!(same);
    let slice: Cell<Option<&[u16]>> = decoded(&held(&of([7_u16, 8].as_slice())))?;
    assert_eq!(slice.get(), Some([7, 8].as_slice()));
    assert_eq!(of(&slice), held(&of([7_u16, 8].as_slice())));
    Ok(())
}

/// A cell another crate's island keeps at `at`, the first cell of nothing else, under `number`.
fn foreign_cell(number: u64, at: u64) -> Vec<u8> {
    bytes(&[
        &number.to_le_bytes(),
        &[2],
        &at.to_le_bytes(),
        &0_u32.to_le_bytes(),
    ])
}

#[test]
fn a_cell_lent_by_where_another_island_keeps_it_is_that_cell_and_goes_home_from_there()
-> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(57, &of(&3_u32));
    let cell: &Cell<u32> = Lent::lend(&mut Input::new(&input), &held)?;
    let at = u64::try_from(std::ptr::from_ref(cell).expose_provenance())
        .map_err(|_| Fault::Malformed(Malformed::Cell))?;
    let answer = act(57, 16, &[])?;
    let (live, place) = answer
        .split_first()
        .ok_or(Fault::Malformed(Malformed::Cell))?;
    assert_eq!(*live, 1);
    assert_eq!(place.get(..8), Some(at.to_le_bytes().as_slice()));
    let other = Held::new();
    let foreign: &Cell<u32> = Lent::lend(&mut Input::new(&foreign_cell(52, at)), &other)?;
    assert!(std::ptr::eq(foreign, cell));
    foreign.set(4);
    drop(other);
    // The other island's loan sends nothing home: the cell is the first's still.
    assert!(news()?.is_empty());
    assert_eq!(act(57, 0, &[])?, bytes(&[&[1], &of(&4_u32)]));
    drop(held);
    assert_eq!(news()?, bytes(&[&57_u64.to_le_bytes(), &of(&4_u32)]));
    // Where a cell no longer is, the island says it is not lent.
    assert_eq!(act(57, 16, &[])?, [0]);
    Ok(())
}

#[test]
fn a_foreign_cell_at_no_address_is_malformed() {
    let held = Held::new();
    assert_eq!(
        <&Cell<u8>>::lend(&mut Input::new(&foreign_cell(61, 0)), &held).err(),
        Some(Malformed::Cell)
    );
}

/// Sends no cell home, in a batch, as it drops with the thread's other values.
struct EndsWithTheThread;

impl Drop for EndsWithTheThread {
    fn drop(&mut self) {
        crate::wire::cells::homeward::together(|| ());
    }
}

std::thread_local! {
    static BEFORE: EndsWithTheThread = const { EndsWithTheThread };
    static AFTER: EndsWithTheThread = const { EndsWithTheThread };
}

#[test]
fn a_value_a_thread_drops_as_it_ends_sends_cells_home_after_the_batch_is_gone() {
    // Whichever order the thread drops its values in, one of these drops after the batch.
    let ended = std::thread::spawn(|| {
        BEFORE.with(|_| ());
        crate::wire::cells::homeward::together(|| ());
        AFTER.with(|_| ());
    })
    .join();
    assert!(ended.is_ok());
}
