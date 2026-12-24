//! Runs lent where the program's allocation of them is whose elements borrow cells or what is
//! lent to change, and runs read within a cell: each lend that overlaps another shares its run,
//! as Rust's do, and what goes home or is given back goes from that one run.

use std::cell::Cell;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering};
use std::vec::Vec;

use super::cells::{act, bytes, lent_cell, news, of};
use super::lend::lent;
use super::shared_runs::{addresses, placed, placed_texts};
use crate::wire::cells::referred::{celled, in_cell, uncelled};
use crate::wire::lend::{Held, Homes};
use crate::wire::{Fault, TooLong};

const LOAN: u8 = 14;
const UNLOAN: u8 = 15;

/// A cell lent again while it is.
fn lent_again(number: u64) -> Vec<u8> {
    bytes(&[&number.to_le_bytes(), &[0]])
}

/// Where `run` lies, then where each of the atomics it refers to does.
fn atomics(run: &[&AtomicU32]) -> Vec<usize> {
    let each = run
        .iter()
        .map(|atomic| ptr::from_ref::<AtomicU32>(*atomic).addr());
    std::iter::once(run.as_ptr().addr()).chain(each).collect()
}

fn loaded(run: &[&AtomicU32]) -> Vec<u32> {
    run.iter()
        .map(|atomic| atomic.load(Ordering::SeqCst))
        .collect()
}

/// Where `run` lies, then where each of the values it refers to does.
fn changing(run: &[&mut u32]) -> Vec<usize> {
    let each = run
        .iter()
        .map(|value| ptr::from_ref::<u32>(&**value).addr());
    std::iter::once(run.as_ptr().addr()).chain(each).collect()
}

/// What a holder gives back of what it was lent to change.
fn given(held: &Held) -> Result<Vec<u8>, TooLong> {
    let mut output = Vec::new();
    held.give_back(&mut output)?;
    Ok(output)
}

#[test]
fn a_run_of_cells_another_call_lends_again_at_once_is_the_same_run() -> Result<(), Fault> {
    const FIRST: u64 = 0x7411;
    const SECOND: u64 = 0x7412;
    let cells = [
        lent_cell(FIRST, &of(&3_u32)),
        lent_cell(SECOND, &of(&4_u32)),
    ];
    let first_lend = placed(0x7401, 0, &cells);
    let (first, second) = (Held::new(), Held::new());
    let run: &[&AtomicU32] = lent(&first_lend, &first)?;
    // Another call is lent the cells by their numbers, and the run where it lies with them.
    assert_eq!(act(FIRST, LOAN, &[])?, [1]);
    assert_eq!(act(SECOND, LOAN, &[])?, [1]);
    let again_lend = placed(0x7401, 0, &[lent_again(FIRST), lent_again(SECOND)]);
    let again: &[&AtomicU32] = lent(&again_lend, &second)?;
    let at = atomics(run);
    assert_eq!(atomics(again), at);
    if let Some(atomic) = again.get(1) {
        atomic.store(9, Ordering::SeqCst);
    }
    assert_eq!(loaded(run), [3, 9]);
    // The first call ends, and the other reaches the run where it was until it ends too.
    drop(first);
    assert_eq!((atomics(again), loaded(again)), (at, [3, 9].to_vec()));
    drop(second);
    let home = |number: u64, value: u32| bytes(&[&[1, 1], &number.to_le_bytes(), &of(&value)]);
    assert_eq!(act(FIRST, UNLOAN, &[])?, home(FIRST, 3));
    assert_eq!(act(SECOND, UNLOAN, &[])?, home(SECOND, 9));
    Ok(())
}

#[test]
fn a_run_read_within_a_cell_is_the_run_another_lend_reads() -> Result<(), Fault> {
    const NUMBER: u64 = 0x7511;
    let texts = ["in", "a", "cell"];
    let (shelf, other) = (Held::new(), Held::new());
    let cell_lend = lent_cell(NUMBER, &placed_texts(0x7501, 0, &texts));
    let cell: &Cell<&[&str]> = lent(&cell_lend, &shelf)?;
    let run: &[&str] = lent(&placed_texts(0x7501, 0, &texts), &other)?;
    let at = addresses(run);
    assert_eq!(addresses(cell.get()), at);
    // The cell goes home with its holder, and what it held stays while the other lend holds it.
    drop(Homes([&shelf]));
    let home = news()?;
    assert_eq!(home.get(..8), Some(NUMBER.to_le_bytes().as_slice()));
    drop(shelf);
    assert_eq!((addresses(run), run.join(" ")), (at, "in a cell".into()));
    Ok(())
}

#[test]
fn lends_of_a_run_lent_to_change_share_it_and_each_gives_its_values_back() -> Result<(), Fault> {
    let values = |first: u32, second: u32| {
        let elements = [first, second].map(|value| value.to_le_bytes().to_vec());
        placed(0x7601, 0, &elements)
    };
    let written = values(1, 2);
    let (first, second) = (Held::new(), Held::answered());
    let one: &[&mut u32] = lent(&written, &first)?;
    let other: &[&mut u32] = lent(&written, &second)?;
    let at = changing(one);
    assert_eq!(changing(other), at);
    let left = bytes(&[&2_u32.to_le_bytes(), &1_u32.to_le_bytes()]);
    assert_eq!(given(&first), Ok(left.clone()));
    // The first lend gave back a copy, so the run refers to its values while the other lends it.
    assert_eq!(
        other.iter().map(|value| **value).collect::<Vec<_>>(),
        [1, 2]
    );
    assert_eq!(given(&second), Ok(left));
    // Both gave back, so the program may change the values and lend them where they lie again.
    let rewritten = values(5, 6);
    let third_held = Held::new();
    let third: &[&mut u32] = lent(&rewritten, &third_held)?;
    assert_eq!(
        third.as_ptr().addr(),
        at.first().copied().unwrap_or_default()
    );
    assert_eq!(
        third.iter().map(|value| **value).collect::<Vec<_>>(),
        [5, 6]
    );
    let left_again = bytes(&[&6_u32.to_le_bytes(), &5_u32.to_le_bytes()]);
    assert_eq!(given(&third_held), Ok(left_again));
    drop((first, second, third_held));
    Ok(())
}

#[test]
fn lends_of_a_run_in_moved_cells_share_it_and_each_sends_its_own_home() -> Result<(), Fault> {
    // A run read within a moved cell, each element a place of the program's it waits for.
    let element = |number: u64, value: u32| bytes(&[&number.to_le_bytes(), &[1], &of(&value)]);
    let run =
        |[earlier, later]: [u64; 2]| placed(0x7801, 0, &[element(earlier, 5), element(later, 6)]);
    let (first_run, second_run) = (run([1001, 1002]), run([1011, 1012]));
    let (first, second) = (Held::new(), Held::new());
    let one: &[&mut u32] = celled(|| lent(&first_run, &first))?;
    let other: &[&mut u32] = celled(|| lent(&second_run, &second))?;
    assert_eq!(changing(one), changing(other));
    // A lend of the run to change beside them shares it too, and gives back its values.
    let changer = Held::new();
    let changed: &[&mut u32] = lent(&placed(0x7801, 0, &[of(&5_u32), of(&6_u32)]), &changer)?;
    assert_eq!(changing(changed), changing(one));
    let left = bytes(&[&6_u32.to_le_bytes(), &5_u32.to_le_bytes()]);
    assert_eq!(given(&changer), Ok(left));
    drop(changer);
    // Last read first, each under the number of the lend that read it.
    let home = |[earlier, later]: [u64; 2]| {
        bytes(&[
            &later.to_le_bytes(),
            &of(&6_u32),
            &earlier.to_le_bytes(),
            &of(&5_u32),
        ])
    };
    // The first holder ends, and sends its places home while the other lend reads the run.
    drop(first);
    assert_eq!(news()?, home([1001, 1002]));
    assert_eq!(
        other.iter().map(|value| **value).collect::<Vec<_>>(),
        [5, 6]
    );
    drop(second);
    assert_eq!(news()?, home([1011, 1012]));
    Ok(())
}

#[test]
fn copies_let_go_of_while_a_cell_is_read_are_let_go_of_outside_it() {
    let depths = celled(|| (in_cell(), uncelled(in_cell), in_cell()));
    assert_eq!(depths, (true, false, true));
    assert!(!in_cell());
}

#[test]
fn a_run_lent_to_change_takes_no_slot_a_borrow_past_its_call_left() -> Result<(), Fault> {
    let written = placed_texts(0x7701, 0, &["kept"]);
    let (longer, changer, fresh) = (Held::answered(), Held::new(), Held::new());
    let kept: &[&str] = lent(&written, &longer)?;
    // The program lends it to change, so its borrow past the call is over, whenever this one is.
    let changed: &mut [&str] = lent(&written, &changer)?;
    assert_ne!(changed.as_ptr().addr(), kept.as_ptr().addr());
    let alone: &mut [&str] = lent(&placed_texts(0x7702, 0, &["kept"]), &fresh)?;
    assert_eq!((changed.len(), alone.len()), (1, 1));
    assert_eq!(given(&changer), given(&fresh));
    drop((longer, changer, fresh));
    Ok(())
}
