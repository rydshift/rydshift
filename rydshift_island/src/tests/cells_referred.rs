//! Mutable references a cell holds, which cross as the places they refer to: the program's by the
//! number it wrote, the island's by the number their address makes.

use std::ptr;
use std::vec::Vec;

use super::cells::{bytes, news, of};
use super::wire::{decoded, encoded};
use crate::wire::cells::referred::celled;
use crate::wire::lend::{Held, Lent};
use crate::wire::{Fault, Input, Malformed};

/// The number of the island's place at `at`.
fn island_place(at: usize) -> Vec<u8> {
    let at = u64::try_from(at).unwrap_or(u64::MAX);
    (at | (1 << 63)).to_le_bytes().to_vec()
}

#[test]
fn a_place_of_the_programs_a_moved_cell_holds_comes_home_among_the_news() -> Result<(), Fault> {
    let input = bytes(&[&901_u64.to_le_bytes(), &[1], &of(&7_u32)]);
    let place: &mut u32 = celled(|| decoded(&input))?;
    assert_eq!(*place, 7);
    *place = 8;
    let at = ptr::from_mut(place).addr();
    // Written with its number, as the island gives the cell's value back.
    let written = celled(|| encoded(&place)).map_err(Fault::from)?;
    assert_eq!(written, bytes(&[&901_u64.to_le_bytes(), &[0], &of(&8_u32)]));
    assert_eq!(news()?, bytes(&[&901_u64.to_le_bytes(), &of(&8_u32)]));
    assert_eq!(news()?, Vec::<u8>::new());
    // Read again under its number, it is the same place, which takes what the program wrote.
    let again: &mut u32 = celled(|| decoded(&bytes(&[&901_u64.to_le_bytes(), &[0], &of(&9_u32)])))?;
    assert_eq!(ptr::from_mut(again).addr(), at);
    assert_eq!(*again, 9);
    Ok(())
}

#[test]
fn a_place_of_the_islands_is_written_by_its_address_and_read_back_into_it() -> Result<(), Fault> {
    let mut held = 3_u32;
    let at = ptr::from_mut(&mut held).addr();
    let written = celled(|| encoded(&&mut held)).map_err(Fault::from)?;
    assert_eq!(written, bytes(&[&island_place(at), &[0], &of(&3_u32)]));
    let back: &mut u32 = celled(|| decoded(&bytes(&[&island_place(at), &[0], &of(&5_u32)])))?;
    assert_eq!(ptr::from_mut(back).addr(), at);
    assert_eq!(held, 5);
    let mut elements = [1_u32, 2, 3];
    let at = ptr::from_mut(&mut elements).addr();
    let written = celled(|| encoded(&&mut elements[..])).map_err(Fault::from)?;
    assert_eq!(
        written,
        bytes(&[&island_place(at), &[0], &of(&[1_u32, 2, 3][..])])
    );
    let back: &mut [u32] =
        celled(|| decoded(&bytes(&[&island_place(at), &[0], &of(&[3_u32, 2, 1][..])])))?;
    assert_eq!(back.len(), 3);
    assert_eq!(elements, [3, 2, 1]);
    let mut text = std::string::String::from("tide");
    let at = text.as_ptr().addr();
    let back: &mut str = celled(|| decoded(&bytes(&[&island_place(at), &[0], &of("TIDE")])))?;
    assert_eq!(back.len(), 4);
    assert_eq!(text.as_mut_str(), "TIDE");
    Ok(())
}

#[test]
fn text_and_elements_of_the_programs_come_home_as_they_were_left() -> Result<(), Fault> {
    let text: &mut str = celled(|| decoded(&bytes(&[&902_u64.to_le_bytes(), &[1], &of("ebb")])))?;
    text.make_ascii_uppercase();
    let elements: &mut [u16] = celled(|| {
        decoded(&bytes(&[
            &903_u64.to_le_bytes(),
            &[1],
            &of(&[4_u16, 5][..]),
        ]))
    })?;
    elements.swap(0, 1);
    assert_eq!(
        news()?,
        bytes(&[
            &902_u64.to_le_bytes(),
            &of("EBB"),
            &903_u64.to_le_bytes(),
            &of(&[5_u16, 4][..])
        ])
    );
    Ok(())
}

#[test]
fn a_mutable_reference_is_read_only_in_a_cell_and_waited_for_only_where_it_is_the_programs() {
    let input = bytes(&[&904_u64.to_le_bytes(), &[0], &of(&1_u32)]);
    assert_eq!(decoded::<&mut u32>(&input).err(), Some(Malformed::Cell));
    let input = bytes(&[&island_place(8), &[1], &of(&1_u32)]);
    assert_eq!(
        celled(|| decoded::<&mut u32>(&input)).err(),
        Some(Malformed::Cell)
    );
    let input = bytes(&[&905_u64.to_le_bytes(), &[2], &of(&1_u32)]);
    assert_eq!(
        celled(|| decoded::<&mut u32>(&input)).err(),
        Some(Malformed::Cell)
    );
}

#[test]
fn a_place_a_moved_cell_lends_goes_home_as_the_call_lets_go_of_it() -> Result<(), Fault> {
    let held = Held::new();
    let input = bytes(&[&906_u64.to_le_bytes(), &[1], &of(&3_u32)]);
    let place: &mut u32 = celled(|| Lent::lend(&mut Input::new(&input), &held))?;
    *place += 4;
    // The call is not over, and nothing has gone home.
    assert_eq!(news()?, Vec::<u8>::new());
    drop(held);
    assert_eq!(news()?, bytes(&[&906_u64.to_le_bytes(), &of(&7_u32)]));
    let held = Held::new();
    let input = bytes(&[&907_u64.to_le_bytes(), &[1], &of("ebb")]);
    let text: &mut str = celled(|| Lent::lend(&mut Input::new(&input), &held))?;
    text.make_ascii_uppercase();
    drop(held);
    assert_eq!(news()?, bytes(&[&907_u64.to_le_bytes(), &of("EBB")]));
    Ok(())
}
