//! An allocation another crate's island shares with the program, crossing to this one where it
//! is: by its pointer, which counts nothing more.

use std::sync::{Arc, Weak};
use std::{borrow::ToOwned, string::String, vec::Vec};

use super::wire::{decoded, encoded};
use crate::wire::Malformed;
use crate::wire::forget::Forget;
use crate::wire::shared::answer_hold;

/// The pointer words of a sized value at `at`, as the program writes them.
fn pointer(at: usize) -> Vec<u8> {
    let word = u64::try_from(at).unwrap_or(u64::MAX);
    [&[1][..], &word.to_le_bytes()].concat()
}

/// A strong reference to the allocation at `at`, written in place of its value.
fn strong(at: usize, lent: bool) -> Vec<u8> {
    [&0_u64.to_le_bytes()[..], &[u8::from(lent), 2], &pointer(at)].concat()
}

/// A weak reference to it, likewise.
fn weak(at: usize, lent: bool) -> Vec<u8> {
    [
        &[1][..],
        &0_u64.to_le_bytes(),
        &[u8::from(lent), 3],
        &pointer(at),
    ]
    .concat()
}

/// What a link answers the program's `act`, given `input` after it.
fn acted(link: u64, act: u8, input: &[u8]) -> Result<Vec<u8>, ()> {
    let mut output = Vec::new();
    let request = [&link.to_le_bytes()[..], &[act], input].concat();
    answer_hold(&request, &mut output).map_err(|_| ())?;
    Ok(output)
}

/// What the program writes to hand over a strong reference to `value`, holding one more of its own.
fn handed(link: u64, value: &str) -> Vec<u8> {
    let mut bytes = encoded(&link).unwrap_or_default();
    bytes.extend([0, 1]);
    bytes.extend(encoded(&value.to_owned()).unwrap_or_default());
    bytes.extend(encoded(&(1_u64, 0_u64)).unwrap_or_default());
    bytes
}

#[test]
fn a_reference_lent_from_another_island_is_where_it_is_and_counts_nothing_more() {
    let shared = Arc::new(7_u32);
    let lent: Arc<u32> = decoded(&strong(Arc::as_ptr(&shared).addr(), true)).unwrap_or_default();
    assert!(Arc::ptr_eq(&shared, &lent));
    assert_eq!(Arc::strong_count(&shared), 1);
    // A clone made within the call counts as any other.
    let cloned = Arc::clone(&lent);
    assert_eq!(Arc::strong_count(&shared), 2);
    lent.forget();
    drop(cloned);
    assert_eq!(Arc::strong_count(&shared), 1);
    let lent: Weak<u32> = decoded(&weak(Arc::as_ptr(&shared).addr(), true)).unwrap_or_default();
    assert!(
        lent.upgrade()
            .is_some_and(|reached| Arc::ptr_eq(&reached, &shared))
    );
    assert_eq!(Arc::weak_count(&shared), 0);
    lent.forget();
    assert_eq!(Arc::weak_count(&shared), 0);
}

#[test]
fn a_reference_lent_from_another_island_is_none_of_a_link_where_it_is() {
    // A link of this island's is where the other's allocation is, as one freed there leaves it.
    let link = 1_102;
    let held: Arc<String> = decoded(&handed(link, "there")).unwrap_or_default();
    let at = Arc::as_ptr(&held).addr();
    let lent: Arc<String> = decoded(&strong(at, true)).unwrap_or_default();
    lent.forget();
    assert_eq!(Arc::strong_count(&held), 2);
    let lent: Weak<String> = decoded(&weak(at, true)).unwrap_or_default();
    lent.forget();
    assert_eq!(Arc::weak_count(&held), 0);
    // The link holds the one reference it was handed, and no weak one.
    assert_eq!(acted(link, 8, &[]), Err(()));
    assert_eq!(acted(link, 7, &[]), Ok(pointer(at)));
    assert_eq!(acted(link, 7, &[]), Err(()));
    assert_eq!(acted(link, 9, &pointer(at)), Ok(Vec::new()));
}

#[test]
fn a_reference_moved_from_another_island_brings_its_count() {
    let shared = Arc::new(3_u32);
    let moved = Arc::into_raw(Arc::clone(&shared)).addr();
    let held: Arc<u32> = decoded(&strong(moved, false)).unwrap_or_default();
    assert_eq!(Arc::strong_count(&shared), 2);
    drop(held);
    assert_eq!(Arc::strong_count(&shared), 1);
    let moved = Weak::into_raw(Arc::downgrade(&shared)).addr();
    let held: Weak<u32> = decoded(&weak(moved, false)).unwrap_or_default();
    assert_eq!(Arc::weak_count(&shared), 1);
    drop(held);
    assert_eq!(Arc::weak_count(&shared), 0);
}

#[test]
fn a_link_surrenders_a_reference_it_holds_and_adopts_one_surrendered() {
    let link = 1_101;
    let held: Arc<String> = decoded(&handed(link, "there")).unwrap_or_default();
    assert_eq!(Arc::strong_count(&held), 2);
    let at = Arc::as_ptr(&held).addr();
    assert_eq!(acted(link, 6, &[]), Ok(pointer(at)));
    assert_eq!(acted(link, 7, &[]), Ok(pointer(at)));
    // The reference surrendered is the program's now, held nowhere: the count goes with it.
    assert_eq!(Arc::strong_count(&held), 2);
    assert_eq!(acted(link, 7, &[]), Err(()));
    assert_eq!(acted(link, 9, &pointer(at)), Ok(Vec::new()));
    assert_eq!(acted(link, 7, &[]), Ok(pointer(at)));
    assert_eq!(acted(link, 9, &pointer(at)), Ok(Vec::new()));
    assert_eq!(Arc::strong_count(&held), 2);
}

#[test]
fn a_pointer_of_another_size_or_a_link_never_made_is_malformed() {
    let shared: Arc<str> = Arc::from("two words");
    let one_word = strong(Arc::as_ptr(&shared).cast::<u8>().addr(), true);
    assert_eq!(
        decoded::<Arc<str>>(&one_word).err(),
        Some(Malformed::Shared)
    );
    assert_eq!(acted(1_102, 6, &[]), Err(()));
    assert_eq!(acted(1_102, 11, &[0]), Err(()));
}
