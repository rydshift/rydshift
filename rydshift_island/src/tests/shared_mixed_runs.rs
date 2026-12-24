//! Runs lent where the program's allocation of them is whose elements borrow cells beside values
//! lent to change: each lend that overlaps another shares its run, and gives back a copy of the
//! values from it, which refers to the cells the first lend read for as long as any lend holds
//! one.

use std::cell::Cell;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::vec::Vec;

use super::cells::{act, bytes, lent_cell, news, of};
use super::lend::lent;
use super::shared_runs::placed;
use crate::wire::lend::{Held, Homes};
use crate::wire::{Fault, TooLong};

const LOAN: u8 = 14;
const UNLOAN: u8 = 15;

/// A cell lent again while it is.
fn lent_again(number: u64) -> Vec<u8> {
    bytes(&[&number.to_le_bytes(), &[0]])
}

/// What a holder gives back of what it was lent to change.
fn given(held: &Held) -> Result<Vec<u8>, TooLong> {
    let mut output = Vec::new();
    held.give_back(&mut output)?;
    Ok(output)
}

type Counter<'run> = &'run mut (u32, &'run AtomicU32);

/// Where `run` lies, then where each of the atomics its elements refer to does.
fn counters(run: &[Counter<'_>]) -> Vec<usize> {
    let each = run
        .iter()
        .map(|element| ptr::from_ref::<AtomicU32>(element.1).addr());
    std::iter::once(run.as_ptr().addr()).chain(each).collect()
}

#[test]
fn lends_of_a_run_lent_to_change_beside_a_cell_share_it_while_the_first_waits() -> Result<(), Fault>
{
    const NUMBER: u64 = 0x7911;
    let element = |cell: Vec<u8>| placed(0x7901, 0, &[bytes(&[&of(&3_u32), &cell])]);
    let first_lend = element(lent_cell(NUMBER, &of(&7_u32)));
    let again_lend = element(lent_again(NUMBER));
    let (first, second) = (Held::new(), Held::new());
    let one: &[Counter<'_>] = lent(&first_lend, &first)?;
    // Another thread's call is lent the cell by its number, and the run where it lies with it.
    assert_eq!(act(NUMBER, LOAN, &[])?, [1]);
    let other: &[Counter<'_>] = lent(&again_lend, &second)?;
    let at = counters(one);
    assert_eq!(counters(other), at);
    let left = bytes(&[&3_u32.to_le_bytes(), &NUMBER.to_le_bytes()]);
    // The first call ends while the other lends the run: it gives back a copy, and what it read of
    // the cell stays, as the other's loan of it does.
    assert_eq!(given(&first), Ok(left.clone()));
    drop(Homes([&first]));
    assert!(news()?.is_empty());
    drop(first);
    assert_eq!(counters(other), at);
    if let Some(element) = other.first() {
        element.1.store(9, Ordering::SeqCst);
    }
    // The values it gives back refer to the cell by its number still.
    assert_eq!(given(&second), Ok(left));
    drop(Homes([&second]));
    drop(second);
    let home = bytes(&[&[1, 1], &NUMBER.to_le_bytes(), &of(&9_u32)]);
    assert_eq!(act(NUMBER, UNLOAN, &[])?, home);
    Ok(())
}

type Shelved<'run> = (&'run mut u32, &'run Cell<&'run mut u32>);

/// Where the cell the first element of `run` refers to lies.
fn shelf_at(run: &[Shelved<'_>]) -> Option<usize> {
    run.first().map(|element| ptr::from_ref(element.1).addr())
}

#[test]
fn lends_of_a_run_whose_elements_hold_a_place_in_a_cell_share_it_and_leave_it_to_the_cell()
-> Result<(), Fault> {
    const NUMBER: u64 = 0x7a11;
    const PLACE: u64 = 0x7a21;
    let place = bytes(&[&PLACE.to_le_bytes(), &[1], &of(&5_u32)]);
    let element = |cell: Vec<u8>| placed(0x7a01, 0, &[bytes(&[&of(&2_u32), &cell])]);
    let (outer, inner) = (Held::new(), Held::new());
    let one: &[Shelved<'_>] = lent(&element(lent_cell(NUMBER, &place)), &outer)?;
    // A call within it lends the run again, and the cell by its number.
    let other: &[Shelved<'_>] = lent(&element(lent_again(NUMBER)), &inner)?;
    assert_eq!(one.as_ptr().addr(), other.as_ptr().addr());
    assert_eq!(shelf_at(one), shelf_at(other));
    // Each gives back its copy of the value lent to change; the place in the cell goes home with
    // the holder that read the cell.
    let left = 2_u32.to_le_bytes().to_vec();
    assert_eq!(given(&inner), Ok(left.clone()));
    drop(Homes([&inner]));
    drop(inner);
    assert!(news()?.is_empty());
    assert_eq!(given(&outer), Ok(left));
    drop(Homes([&outer]));
    let home = news()?;
    assert_eq!(home.get(..8), Some(NUMBER.to_le_bytes().as_slice()));
    drop(outer);
    Ok(())
}
