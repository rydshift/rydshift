//! A place a moved cell refers to, whose value refers to a cell the same call lent, goes home
//! after that cell, and writes it by the cell's number: however its holder lets go, alone, with
//! the other holders of its call, or once another thread's loan of the cell is over.

use std::sync::atomic::{AtomicU32, Ordering};
use std::vec::Vec;

use super::cells::{act, bytes, lent_cell, news, of};
use super::lend::lent;
use crate::wire::Fault;
use crate::wire::cells::referred::celled;
use crate::wire::lend::{Held, Homes};

const LOAN: u8 = 14;
const UNLOAN: u8 = 15;

type Counted<'held> = &'held mut (u32, &'held AtomicU32);

/// A place `place` the program waits for, holding 3 beside atomic `number`, lent first, of 7.
fn counted(place: u64, number: u64) -> Vec<u8> {
    bytes(&[
        &place.to_le_bytes(),
        &[1],
        &of(&3_u32),
        &lent_cell(number, &of(&7_u32)),
    ])
}

/// Changes the place to 4 and the atomic to 8.
fn change(counted: Counted<'_>) {
    counted.0 = 4;
    counted.1.store(8, Ordering::SeqCst);
}

/// The atomic home under `number`, then the place home under `place`, naming the atomic by it.
fn home(place: u64, number: u64) -> Vec<u8> {
    bytes(&[
        &number.to_le_bytes(),
        &of(&8_u32),
        &place_home(place, number),
    ])
}

fn place_home(place: u64, number: u64) -> Vec<u8> {
    bytes(&[&place.to_le_bytes(), &of(&4_u32), &number.to_le_bytes()])
}

#[test]
fn a_place_home_names_a_cell_its_holder_lent_by_its_number() -> Result<(), Fault> {
    const PLACE: u64 = 0x7b21;
    const NUMBER: u64 = 0x7b11;
    let held = Held::new();
    let place: Counted<'_> = celled(|| lent(&counted(PLACE, NUMBER), &held))?;
    change(place);
    drop(held);
    assert_eq!(news()?, home(PLACE, NUMBER));
    Ok(())
}

#[test]
fn a_place_home_names_the_cell_where_the_holders_of_its_call_let_go_together() -> Result<(), Fault>
{
    const PLACE: u64 = 0x7c21;
    const NUMBER: u64 = 0x7c11;
    let (other, held) = (Held::new(), Held::new());
    let beside: &u32 = lent(&of(&1_u32), &other)?;
    assert_eq!(*beside, 1);
    let place: Counted<'_> = celled(|| lent(&counted(PLACE, NUMBER), &held))?;
    change(place);
    drop(Homes([&other, &held]));
    assert_eq!(news()?, home(PLACE, NUMBER));
    drop((other, held));
    assert!(news()?.is_empty());
    Ok(())
}

#[test]
fn a_place_home_names_the_cell_once_another_threads_loan_of_it_is_over() -> Result<(), Fault> {
    const PLACE: u64 = 0x7d21;
    const NUMBER: u64 = 0x7d11;
    let held = Held::new();
    let place: Counted<'_> = celled(|| lent(&counted(PLACE, NUMBER), &held))?;
    assert_eq!(act(NUMBER, LOAN, &[])?, [1]);
    change(place);
    drop(held);
    assert!(news()?.is_empty());
    let unloaned = bytes(&[&[1, 1], &NUMBER.to_le_bytes(), &of(&8_u32)]);
    assert_eq!(act(NUMBER, UNLOAN, &[])?, unloaned);
    assert_eq!(news()?, place_home(PLACE, NUMBER));
    Ok(())
}
