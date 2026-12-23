//! Atomics, once cells and locks the program lends, reached by number from any thread, and those
//! that move.

use std::cell::OnceCell;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock, RwLock};
use std::{string::String, thread, vec::Vec};

use super::cells::{act, bytes, lent_cell, news, of};
use super::wire::decoded;
use crate::wire::lend::{Held, Lent};
use crate::wire::{Fault, Give, Input, Malformed};

const GET: u8 = 0;
const SET: u8 = 1;
const BORROW: u8 = 3;
const RELEASE: u8 = 5;
const TAKE: u8 = 6;
const PUT: u8 = 7;
const EXCHANGE: u8 = 9;
const LOCK: u8 = 10;
const POISONED: u8 = 12;
const CLEAR_POISON: u8 = 13;

#[test]
fn a_lent_atomic_is_changed_where_it_is_the_value_read_from_any_thread() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(101, &of(&5_u32));
    let atomic: &AtomicU32 = Lent::lend(&mut Input::new(&input), &held)?;
    atomic.fetch_add(1, Ordering::SeqCst);
    assert_eq!(act(101, GET, &[])?, bytes(&[&[1], &of(&6_u32)]));
    let exchange = |current: u32, new: u32| act(101, EXCHANGE, &bytes(&[&of(&current), &of(&new)]));
    assert_eq!(exchange(5, 9)?, bytes(&[&[1, 0], &of(&6_u32)]));
    assert_eq!(exchange(6, 9)?, bytes(&[&[1, 1], &of(&6_u32)]));
    // Another thread reaches it by the same number.
    let other = thread::scope(|scope| scope.spawn(|| act(101, SET, &of(&12_u32))).join());
    assert_eq!(other.ok().transpose()?, Some([1].to_vec()));
    assert_eq!(atomic.load(Ordering::SeqCst), 12);
    drop(held);
    assert_eq!(news()?, bytes(&[&101_u64.to_le_bytes(), &of(&12_u32)]));
    Ok(())
}

#[test]
fn a_lent_once_cell_is_set_once_and_read_as_a_copy() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(111, &[0]);
    let cell: &OnceCell<u8> = Lent::lend(&mut Input::new(&input), &held)?;
    assert_eq!(act(111, GET, &[])?, [1, 0]);
    assert_eq!(act(111, SET, &of(&4_u8))?, [1, 1]);
    assert_eq!(act(111, SET, &of(&5_u8))?, [1, 0]);
    assert_eq!(cell.get(), Some(&4));
    assert_eq!(act(111, GET, &[])?, [1, 1, 4]);
    let lock_input = lent_cell(112, &[1, 9]);
    let lock: &OnceLock<u8> = Lent::lend(&mut Input::new(&lock_input), &held)?;
    assert_eq!(lock.get(), Some(&9));
    drop(held);
    let expected = bytes(&[
        &111_u64.to_le_bytes(),
        &[1, 4],
        &112_u64.to_le_bytes(),
        &[1, 9],
    ]);
    assert_eq!(news()?, expected);
    Ok(())
}

#[test]
fn a_lent_mutex_is_taken_in_the_island_and_poisoned_by_a_panicking_program() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(
        121,
        &bytes(&[&0_i32.to_le_bytes(), &[0], &of(&String::from("held"))]),
    );
    let lock: &Mutex<String> = Lent::lend(&mut Input::new(&input), &held)?;
    let guard = lock.lock();
    assert_eq!(act(121, TAKE, &[])?, [1, 0]);
    drop(guard);
    assert_eq!(
        act(121, TAKE, &[])?,
        bytes(&[&[1, 1, 0], &of(&String::from("held"))])
    );
    assert!(lock.try_lock().is_err());
    act(121, PUT, &bytes(&[&of(&String::from("put back")), &[1]]))?;
    assert_eq!(act(121, POISONED, &[])?, [1, 1]);
    assert!(lock.is_poisoned());
    act(121, CLEAR_POISON, &[])?;
    assert!(!lock.is_poisoned());
    assert_eq!(
        act(121, LOCK, &[])?,
        bytes(&[&[1, 0], &of(&String::from("put back"))])
    );
    act(121, PUT, &bytes(&[&of(&String::from("again")), &[0]]))?;
    assert_eq!(
        lock.lock().map(|value| value.clone()).ok(),
        Some(String::from("again"))
    );
    drop(held);
    let expected = bytes(&[
        &121_u64.to_le_bytes(),
        &[0, 0, 1],
        &of(&String::from("again")),
    ]);
    assert_eq!(news()?, expected);
    Ok(())
}

#[test]
fn a_mutex_the_program_holds_as_it_lends_it_holds_nothing_until_it_lets_go() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(131, &bytes(&[&(-1_i32).to_le_bytes(), &[0]]));
    let lock: &Mutex<String> = Lent::lend(&mut Input::new(&input), &held)?;
    assert!(lock.try_lock().is_err());
    act(131, PUT, &bytes(&[&of(&String::from("let go")), &[0]]))?;
    assert_eq!(
        lock.lock().map(|value| value.clone()).ok(),
        Some(String::from("let go"))
    );
    drop(held);
    assert_eq!(
        news()?,
        bytes(&[
            &131_u64.to_le_bytes(),
            &[0, 0, 1],
            &of(&String::from("let go"))
        ])
    );
    Ok(())
}

#[test]
fn a_lent_rw_lock_is_read_as_a_copy_and_written_as_a_mutex_is() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(141, &bytes(&[&0_i32.to_le_bytes(), &[0], &of(&3_u8)]));
    let lock: &RwLock<u8> = Lent::lend(&mut Input::new(&input), &held)?;
    assert_eq!(act(141, BORROW, &[])?, [1, 1, 0, 3]);
    assert!(lock.try_write().is_err());
    assert_eq!(act(141, TAKE, &[])?, [1, 0]);
    act(141, RELEASE, &[])?;
    assert_eq!(act(141, TAKE, &[])?, [1, 1, 0, 3]);
    act(141, PUT, &[4, 0])?;
    assert_eq!(lock.read().map(|value| *value).ok(), Some(4));
    drop(held);
    assert_eq!(news()?, bytes(&[&141_u64.to_le_bytes(), &[0, 0, 1, 4]]));
    Ok(())
}

#[test]
fn locks_and_atomics_that_move_cross_as_how_they_are_held_and_what_they_hold()
-> Result<(), Malformed> {
    let moved = |state: &[u8], value: &[u8]| bytes(&[&0_u64.to_le_bytes(), state, value]);
    let atomic: AtomicU32 = decoded(&moved(&[], &of(&7_u32)))?;
    assert_eq!(atomic.load(Ordering::SeqCst), 7);
    let poisoned: Mutex<u8> = decoded(&moved(&[0, 1], &[2]))?;
    assert!(poisoned.is_poisoned());
    let locked: Mutex<u8> = decoded(&moved(&[1, 0], &[2]))?;
    assert!(locked.try_lock().is_err());
    let mut given = Vec::new();
    assert_eq!(locked.give(&mut given), Ok(()));
    assert_eq!(given, moved(&[1, 0], &[2]));
    for state in [0_i8, 1, -1] {
        let written = moved(&[state.to_le_bytes()[0], 0], &[5]);
        let lock: RwLock<u8> = decoded(&written)?;
        assert_eq!(lock.try_read().is_ok(), state >= 0);
        assert_eq!(lock.try_write().is_ok(), state == 0);
        let mut output = Vec::new();
        assert_eq!(lock.give(&mut output), Ok(()));
        assert_eq!(output, written);
    }
    let once: OnceLock<u8> = decoded(&moved(&[1], &[6]))?;
    assert_eq!(once.get(), Some(&6));
    Ok(())
}

const LOAN: u8 = 14;
const UNLOAN: u8 = 15;

#[test]
fn a_cell_another_call_reaches_goes_home_as_the_last_call_ends() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(151, &of(&3_u32));
    let atomic: &AtomicU32 = Lent::lend(&mut Input::new(&input), &held)?;
    let at: *const AtomicU32 = atomic;
    // Another thread's call lends it again, and goes on reaching it after the first call ends.
    let other = thread::scope(|scope| scope.spawn(|| act(151, LOAN, &[])).join());
    assert_eq!(other.ok().transpose()?, Some([1].to_vec()));
    drop(held);
    assert!(news()?.is_empty());
    assert_eq!(act(151, SET, &of(&4_u32))?, [1]);
    // SAFETY: the box the cell is in stays until the last loan of it is over.
    assert_eq!(unsafe { &*at }.load(Ordering::SeqCst), 4);
    let ended = thread::scope(|scope| scope.spawn(|| act(151, UNLOAN, &[])).join());
    let home = bytes(&[&[1, 1], &151_u64.to_le_bytes(), &of(&4_u32)]);
    assert_eq!(ended.ok().transpose()?, Some(home));
    assert_eq!(act(151, GET, &[])?, [0]);
    assert_eq!(act(151, LOAN, &[])?, [0]);
    Ok(())
}

#[test]
fn a_loan_that_ends_before_the_first_call_leaves_the_cell_to_it() -> Result<(), Fault> {
    let held = Held::new();
    let input = lent_cell(161, &of(&8_u32));
    let _atomic: &AtomicU32 = Lent::lend(&mut Input::new(&input), &held)?;
    assert_eq!(act(161, LOAN, &[])?, [1]);
    assert_eq!(act(161, UNLOAN, &[])?, [1, 0]);
    drop(held);
    assert_eq!(news()?, bytes(&[&161_u64.to_le_bytes(), &of(&8_u32)]));
    Ok(())
}

#[test]
fn a_call_is_granted_a_cell_only_where_it_then_reaches_it() -> Result<(), Fault> {
    const FIRST: u64 = 1_000_000;
    const LAST: u64 = 1_020_000;
    // The cell the first call lends, and the last one the other thread asked for.
    let (lent, asked) = (AtomicU64::new(0), AtomicU64::new(0));
    // Another thread's calls ask for the cell without pause, so that some ask as it leaves.
    let asking = || -> Result<Option<u64>, Fault> {
        loop {
            let number = lent.load(Ordering::SeqCst);
            if number == LAST {
                return Ok(None);
            }
            let granted = number != 0 && act(number, LOAN, &[])? == [1];
            asked.store(number, Ordering::SeqCst);
            if granted {
                if act(number, GET, &[])?.first() != Some(&1) {
                    return Ok(Some(number));
                }
                act(number, UNLOAN, &[])?;
            }
        }
    };
    let unreached = thread::scope(|scope| -> Result<Option<u64>, Fault> {
        let other = scope.spawn(asking);
        for number in FIRST..LAST {
            let held = Held::new();
            let input = lent_cell(number, &of(&7_u32));
            let _atomic: &AtomicU32 = Lent::lend(&mut Input::new(&input), &held)?;
            lent.store(number, Ordering::SeqCst);
            while asked.load(Ordering::SeqCst) != number && !other.is_finished() {
                std::hint::spin_loop();
            }
            drop(held);
            news()?;
        }
        lent.store(LAST, Ordering::SeqCst);
        Ok(other.join().ok().transpose()?.flatten())
    })?;
    assert_eq!(unreached, None);
    Ok(())
}
