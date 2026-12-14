//! Allocations the program and the island share: each test uses links of its own, as the links
//! are the island's for every thread.

use std::sync::Arc;
use std::{borrow::ToOwned, rc::Rc};
use std::{string::String, vec::Vec};

use super::wire::{decoded, encoded};
use crate::wire::forget::Forget;
use crate::wire::shared::{Change, answer_counts, answer_hold, answer_upgrade};
use crate::wire::{Encode, Give, Malformed};

/// What the program writes as it hands over one strong reference to `value`, moved, holding
/// `strong` and `weak` of its own once it has.
fn handed<Value: Encode + ?Sized>(link: u64, strong: u64, weak: u64, value: &Value) -> Vec<u8> {
    written(link, false, strong, weak, value)
}

/// The same, lent for a call.
fn lent<Value: Encode + ?Sized>(link: u64, strong: u64, weak: u64, value: &Value) -> Vec<u8> {
    written(link, true, strong, weak, value)
}

fn written<Value: Encode + ?Sized>(
    link: u64,
    lent: bool,
    strong: u64,
    weak: u64,
    value: &Value,
) -> Vec<u8> {
    let mut bytes = encoded(&link).unwrap_or_default();
    bytes.extend(encoded(&lent).unwrap_or_default());
    bytes.push(1);
    bytes.extend(encoded(value).unwrap_or_default());
    for part in [strong, weak] {
        bytes.extend(encoded(&part).unwrap_or_default());
    }
    bytes
}

/// One of a link the island has read.
fn known(link: u64, lent: bool, strong: u64, weak: u64) -> Vec<u8> {
    let counted = [strong.to_le_bytes(), weak.to_le_bytes()].concat();
    [&link.to_le_bytes()[..], &[u8::from(lent), 0], &counted].concat()
}

fn counts(link: u64) -> (u64, u64) {
    let mut output = Vec::new();
    assert!(answer_counts(&link.to_le_bytes(), &mut output).is_ok());
    let strong = decoded::<u64>(output.get(..8).unwrap_or_default()).unwrap_or(u64::MAX);
    let weak = decoded::<u64>(output.get(8..).unwrap_or_default()).unwrap_or(u64::MAX);
    (strong, weak)
}

/// Whether the program's making or letting go of a reference let go of the last strong one.
fn hold(link: u64, change: Change) -> bool {
    let mut input = link.to_le_bytes().to_vec();
    input.push(match change {
        Change::RetainStrong => 0,
        Change::ReleaseStrong => 1,
        Change::RetainWeak => 2,
        Change::ReleaseWeak => 3,
        Change::HandStrong => 4,
        Change::HandWeak => 5,
    });
    input.push(0);
    let mut output = Vec::new();
    assert!(answer_hold(&input, &mut output).is_ok());
    decoded::<bool>(&output).unwrap_or(false)
}

/// What the program writes to upgrade a weak reference, and whether it wants the value.
fn upgrading(link: u64, wants_value: bool) -> Vec<u8> {
    let mut bytes = link.to_le_bytes().to_vec();
    bytes.push(u8::from(wants_value));
    bytes
}

#[test]
fn an_allocation_the_program_hands_over_counts_the_references_on_both_sides() {
    let link = 1_001;
    let held: Arc<String> = decoded(&handed(link, 1, 0, &"hi".to_owned())).unwrap_or_default();
    assert_eq!(held.as_str(), "hi");
    assert_eq!(Arc::strong_count(&held), 2);
    assert_eq!(counts(link), (2, 0));
    drop(held);
    assert_eq!(counts(link), (1, 0));
    // The program's was the last, so the program drops the value and the island its copy.
    assert!(hold(link, Change::ReleaseStrong));
    assert_eq!(counts(link), (0, 0));
}

#[test]
fn the_island_lets_go_of_the_last_reference_and_drops_the_value_itself() {
    let link = 1_002;
    let held: Arc<String> = decoded(&handed(link, 2, 0, &"two".to_owned())).unwrap_or_default();
    assert!(!hold(link, Change::ReleaseStrong));
    assert!(!hold(link, Change::ReleaseStrong));
    assert_eq!(Arc::strong_count(&held), 1);
}

#[test]
fn a_link_the_island_has_read_is_handed_over_without_its_value() {
    let link = 1_003;
    let first: Arc<String> = decoded(&handed(link, 2, 0, &"ab".to_owned())).unwrap_or_default();
    let again: Arc<String> = decoded(&known(link, false, 1, 0)).unwrap_or_default();
    assert!(Arc::ptr_eq(&first, &again));
    assert_eq!(counts(link), (3, 0));
    // The value is written once: a second is no way to change it.
    assert_eq!(
        decoded::<Arc<String>>(&handed(link, 0, 0, &"cd".to_owned())).err(),
        Some(Malformed::Shared)
    );
}

#[test]
fn a_reference_lent_for_a_call_is_the_programs_again_once_it_is_over() {
    let link = 1_004;
    let held: Arc<u32> = decoded(&lent(link, 0, 0, &7_u32)).unwrap_or_default();
    // The program holds no reference but the one it lent, which the island holds for the call.
    assert_eq!(counts(link), (1, 0));
    assert_eq!(Arc::strong_count(&held), 1);
    // The program clones it within the call, and lets go of the clone.
    assert!(!hold(link, Change::RetainStrong));
    assert_eq!(Arc::strong_count(&held), 2);
    assert!(!hold(link, Change::ReleaseStrong));
    held.forget();
    assert_eq!(counts(link), (1, 0));
    assert!(hold(link, Change::ReleaseStrong));
}

#[test]
fn a_reference_lent_again_within_the_call_it_was_lent_to_is_let_go_of_after() {
    let link = 1_008;
    let first: Arc<u32> = decoded(&lent(link, 0, 0, &5_u32)).unwrap_or_default();
    let again: Arc<u32> = decoded(&known(link, true, 0, 0)).unwrap_or_default();
    assert!(Arc::ptr_eq(&first, &again));
    assert_eq!(counts(link), (2, 0));
    again.forget();
    assert_eq!(counts(link), (1, 0));
    first.forget();
    assert_eq!(counts(link), (1, 0));
    assert!(hold(link, Change::ReleaseStrong));
}

#[test]
fn what_the_program_tells_of_a_link_before_the_island_reads_it_is_counted_as_it_reads_it() {
    let link = 1_009;
    // Another thread clones the reference while this one hands it over.
    assert!(!hold(link, Change::RetainStrong));
    assert!(!hold(link, Change::RetainWeak));
    let held: Arc<u8> = decoded(&handed(link, 1, 0, &3_u8)).unwrap_or_default();
    assert_eq!(counts(link), (3, 1));
    drop(held);
    assert!(!hold(link, Change::ReleaseWeak));
    assert!(!hold(link, Change::ReleaseStrong));
    assert!(hold(link, Change::ReleaseStrong));
}

#[test]
fn a_weak_reference_of_the_programs_upgrades_while_the_island_holds_a_strong_one() {
    let link = 1_005;
    let held: Arc<u32> = decoded(&handed(link, 0, 1, &9_u32)).unwrap_or_default();
    assert_eq!(counts(link), (1, 1));
    let mut output = Vec::new();
    assert!(answer_upgrade(&upgrading(link, false), &mut output).is_ok());
    assert_eq!(output, [1]);
    assert_eq!(counts(link), (2, 1));
    drop(held);
    assert!(hold(link, Change::ReleaseStrong));
    let mut output = Vec::new();
    assert!(answer_upgrade(&upgrading(link, false), &mut output).is_ok());
    assert_eq!(output, [0]);
}

#[test]
fn an_allocation_the_island_gives_is_linked_once_and_held_for_the_program() {
    let held = Arc::new("given".to_owned());
    let mut output = Vec::new();
    assert!(Arc::clone(&held).give(&mut output).is_ok());
    let link = decoded::<u64>(output.get(..8).unwrap_or_default()).unwrap_or_default();
    assert_ne!(link & (1 << 63), 0);
    assert_eq!(counts(link), (2, 0));
    let mut again = Vec::new();
    assert!(Arc::clone(&held).give(&mut again).is_ok());
    assert_eq!(again.get(..8), output.get(..8));
    assert_eq!(counts(link), (3, 0));
    assert!(!hold(link, Change::ReleaseStrong));
    assert!(!hold(link, Change::ReleaseStrong));
    assert_eq!(Arc::strong_count(&held), 1);
}

#[test]
fn text_and_a_slice_are_shared_where_they_were_made() {
    let (text, slice) = (1_006, 1_010);
    let held: Rc<str> = decoded(&handed(text, 1, 1, "abc")).unwrap_or_else(|_| Rc::from(""));
    assert_eq!(&*held, "abc");
    assert_eq!(counts(text), (2, 1));
    let held: Arc<[u16]> = decoded(&handed(slice, 1, 1, [5_u16, 6].as_slice())).unwrap_or_default();
    assert_eq!(*held, [5, 6]);
    assert_eq!(counts(slice), (2, 1));
    // More elements than the bytes left could have are refused before room is made for them.
    let many = [&handed(1_011, 0, 0, &u32::MAX)[..14], &[0]].concat();
    assert!(decoded::<Arc<[u16]>>(&many).is_err());
}

#[test]
fn a_weak_reference_to_a_value_without_a_size_may_point_nowhere() {
    assert!(decoded::<std::sync::Weak<[u16]>>(&[0]).is_ok_and(|weak| weak.upgrade().is_none()));
    let text = decoded::<std::rc::Weak<str>>(&[0]);
    assert_eq!(
        text.as_ref().ok().and_then(|weak| encoded(weak).ok()),
        Some(Vec::from([0]))
    );
    assert!(text.is_ok_and(|weak| weak.upgrade().is_none()));
}

#[test]
fn a_link_of_another_type_or_one_the_island_never_made_is_malformed() {
    let link = 1_007;
    let held: Arc<u32> = decoded(&handed(link, 1, 0, &1_u32)).unwrap_or_default();
    assert_eq!(
        decoded::<Arc<u64>>(&handed(link, 1, 0, &1_u64)).err(),
        Some(Malformed::Shared)
    );
    assert_eq!(
        decoded::<Arc<u32>>(&handed((1 << 63) | 5, 1, 0, &1_u32)).err(),
        Some(Malformed::Shared)
    );
    drop(held);
}
